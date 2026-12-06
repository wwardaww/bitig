//! The TSF text input processor: key handling, composition and candidate UI.

use std::cell::{Cell, RefCell};
use std::mem::ManuallyDrop;
use std::rc::Rc;

use bitig_core::{ImeSession, InputMode};
use windows::core::{implement, ComObject, Error, Interface, Ref, Result, BOOL, GUID};
use windows::Win32::Foundation::{E_FAIL, E_INVALIDARG, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::MapWindowPoints;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, GetKeyboardLayout, GetKeyboardState, ToUnicodeEx, VIRTUAL_KEY, VK_BACK,
    VK_CAPITAL, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_F6, VK_F7, VK_F8, VK_F9,
    VK_HOME, VK_INSERT, VK_LCONTROL, VK_LEFT, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_NEXT,
    VK_NUMLOCK, VK_PRIOR, VK_RCONTROL, VK_RETURN, VK_RIGHT, VK_RMENU, VK_RSHIFT, VK_RWIN,
    VK_SCROLL, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
};
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, IEnumTfDisplayAttributeInfo, ITfCategoryMgr, ITfCompartmentMgr,
    ITfComposition, ITfCompositionSink, ITfCompositionSink_Impl, ITfContext, ITfContextComposition,
    ITfDisplayAttributeInfo, ITfDisplayAttributeProvider, ITfDisplayAttributeProvider_Impl,
    ITfDocumentMgr, ITfEditSession, ITfInsertAtSelection, ITfKeyEventSink, ITfKeyEventSink_Impl,
    ITfKeystrokeMgr, ITfLangBarItemButton, ITfLangBarItemMgr, ITfRange, ITfSource,
    ITfTextInputProcessorEx, ITfTextInputProcessorEx_Impl, ITfTextInputProcessor_Impl,
    ITfThreadMgr, ITfThreadMgrEventSink, ITfThreadMgrEventSink_Impl, GUID_COMPARTMENT_EMPTYCONTEXT,
    GUID_COMPARTMENT_KEYBOARD_DISABLED, GUID_PROP_ATTRIBUTE, INSERT_TEXT_AT_SELECTION_FLAGS,
    TF_AE_NONE, TF_ANCHOR_END, TF_CONTEXT_EDIT_CONTEXT_FLAGS, TF_ES_ASYNCDONTCARE, TF_ES_READWRITE,
    TF_ES_SYNC, TF_E_SYNCHRONOUS, TF_IAS_QUERYONLY, TF_SELECTION, TF_SELECTIONSTYLE,
};
use windows::Win32::UI::WindowsAndMessaging::{GetGUIThreadInfo, GUITHREADINFO};
use windows_core::IUnknownImpl;

use crate::candidate_window::CandidateWindow;
use crate::display_attribute::{DisplayAttributeInfo, EnumDisplayAttributeInfo};
use crate::edit_session::EditSession;
use crate::globals::{
    load_saved_mode, next_mode, save_mode, utf16, GUID_BITIG_DISPLAY_ATTRIBUTE_INPUT,
    ORKHON_SEPARATOR,
};
use crate::langbar::LangBarButton;

const INVALID_COOKIE: u32 = u32::MAX;
/// Punctuation that commits the selected candidate and is then inserted itself.
const COMMIT_PUNCTUATION: &str = ".,!?;:()[]{}\"'/-";

fn flags(sync: bool) -> TF_CONTEXT_EDIT_CONTEXT_FLAGS {
    let mode = if sync {
        TF_ES_SYNC
    } else {
        TF_ES_ASYNCDONTCARE
    };
    TF_CONTEXT_EDIT_CONTEXT_FLAGS(mode.0 | TF_ES_READWRITE.0)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum KeyAction {
    Pass,
    SetMode(InputMode),
    CycleMode,
    Cancel,
    Backspace,
    MoveSelection(i32),
    CommitPlain,
    SelectNumber(usize),
    Space,
    Compose(String),
    CommitWith(String),
    CommitAndPass,
}

#[implement(
    ITfTextInputProcessorEx,
    ITfThreadMgrEventSink,
    ITfKeyEventSink,
    ITfCompositionSink,
    ITfDisplayAttributeProvider
)]
pub struct TextService {
    thread_mgr: RefCell<Option<ITfThreadMgr>>,
    client_id: Cell<u32>,
    thread_mgr_cookie: Cell<u32>,
    key_sink_advised: Cell<bool>,
    input_atom: Cell<u32>,
    session: RefCell<ImeSession>,
    composition: RefCell<Option<ITfComposition>>,
    composition_ctx: RefCell<Option<ITfContext>>,
    langbar: RefCell<Option<ComObject<LangBarButton>>>,
    candidates: Box<CandidateWindow>,
    anchor: Cell<RECT>,
}

impl TextService {
    pub fn new() -> Self {
        Self {
            thread_mgr: RefCell::new(None),
            client_id: Cell::new(0),
            thread_mgr_cookie: Cell::new(INVALID_COOKIE),
            key_sink_advised: Cell::new(false),
            input_atom: Cell::new(0),
            session: RefCell::new(ImeSession::new()),
            composition: RefCell::new(None),
            composition_ctx: RefCell::new(None),
            langbar: RefCell::new(None),
            candidates: Box::default(),
            anchor: Cell::new(RECT::default()),
        }
    }

    pub fn current_mode(&self) -> InputMode {
        self.session.borrow().mode()
    }

    pub fn menu_owner_window(&self) -> Option<windows::Win32::Foundation::HWND> {
        self.candidates.handle()
    }

    fn has_composition(&self) -> bool {
        self.composition.borrow().is_some()
    }

    fn release_composition(&self) {
        self.composition.borrow_mut().take();
        self.composition_ctx.borrow_mut().take();
    }

    fn refresh_langbar(&self) {
        let button = self.langbar.borrow().clone();
        if let Some(button) = button {
            button.refresh();
        }
    }

    /// Picks up a mode chosen in another application.
    fn sync_saved_mode(&self) {
        let Some(saved) = load_saved_mode() else {
            return;
        };
        let changed = {
            let mut s = self.session.borrow_mut();
            if s.mode() != saved && s.preedit().is_empty() {
                s.set_mode(saved);
                true
            } else {
                false
            }
        };
        if changed {
            self.refresh_langbar();
        }
    }

    /// Switches the script mode. `ctx` is the context of the key event that
    /// requested it (synchronous edit) or `None` for language bar clicks.
    pub fn apply_mode(this: &ComObject<Self>, mode: InputMode, ctx: Option<&ITfContext>) {
        // Switching to Latin keeps what was typed so far as plain text.
        let commit = {
            let mut s = this.session.borrow_mut();
            let keep = if mode == InputMode::Latin {
                s.preedit().to_string()
            } else {
                String::new()
            };
            s.set_mode(mode);
            keep
        };
        save_mode(mode);
        this.refresh_langbar();

        let target = ctx
            .cloned()
            .or_else(|| this.composition_ctx.borrow().clone());
        match target {
            Some(target) if this.has_composition() || !commit.is_empty() => {
                Self::render(this, &target, commit, ctx.is_some());
            }
            _ => this.update_candidates(None),
        }
    }

    fn request_edit(
        this: &ComObject<Self>,
        ctx: &ITfContext,
        session: &ITfEditSession,
        sync: bool,
    ) {
        let client = this.client_id.get();
        let result = unsafe { ctx.RequestEditSession(client, session, flags(sync)) };
        if sync && matches!(result, Ok(hr) if hr == TF_E_SYNCHRONOUS) {
            // The document could not be locked synchronously: queue it instead.
            let _ = unsafe { ctx.RequestEditSession(client, session, flags(false)) };
        }
    }

    /// Writes `commit` into the document and shows the current preedit as composition.
    fn render(this: &ComObject<Self>, ctx: &ITfContext, commit: String, sync: bool) {
        let preedit = utf16(this.session.borrow().preedit());
        let commit = utf16(&commit);
        let svc = this.clone();
        let target = ctx.clone();
        let session =
            EditSession::create(move |ec| Self::do_render(&svc, ec, &target, &commit, &preedit));
        Self::request_edit(this, ctx, &session, sync);
    }

    fn do_render(
        this: &ComObject<Self>,
        ec: u32,
        ctx: &ITfContext,
        commit: &[u16],
        preedit: &[u16],
    ) -> Result<()> {
        let stale = this
            .composition_ctx
            .borrow()
            .as_ref()
            .is_some_and(|c| c != ctx);
        if stale {
            this.release_composition();
        }

        if !commit.is_empty() {
            if this.has_composition() {
                this.set_composition_text(ec, ctx, commit, false)?;
                this.end_composition(ec, ctx);
            } else {
                insert_at_selection(ec, ctx, commit)?;
            }
        }

        if !preedit.is_empty() {
            if !this.has_composition() {
                Self::start_composition(this, ec, ctx)?;
            }
            this.set_composition_text(ec, ctx, preedit, true)?;
        } else if this.has_composition() {
            this.set_composition_text(ec, ctx, &[], false)?;
            this.end_composition(ec, ctx);
        }

        this.update_candidates(Some((ec, ctx)));
        Ok(())
    }

    fn start_composition(this: &ComObject<Self>, ec: u32, ctx: &ITfContext) -> Result<()> {
        let insert: ITfInsertAtSelection = ctx.cast()?;
        let range = unsafe { insert.InsertTextAtSelection(ec, TF_IAS_QUERYONLY, &[])? };
        let context_composition: ITfContextComposition = ctx.cast()?;
        let sink: ITfCompositionSink = this.to_interface();
        let composition = unsafe { context_composition.StartComposition(ec, &range, &sink)? };
        *this.composition.borrow_mut() = Some(composition);
        *this.composition_ctx.borrow_mut() = Some(ctx.clone());
        set_selection(ec, ctx, &range)
    }

    fn set_composition_text(
        &self,
        ec: u32,
        ctx: &ITfContext,
        text: &[u16],
        underline: bool,
    ) -> Result<()> {
        let composition = self.composition.borrow().clone();
        let composition = composition.ok_or_else(|| Error::from(E_FAIL))?;
        let range = unsafe { composition.GetRange()? };
        unsafe { range.SetText(ec, 0, text)? };
        if underline {
            self.apply_input_attribute(ec, ctx, &range);
        } else {
            clear_attribute(ec, ctx, &range);
        }
        let caret = unsafe { range.Clone()? };
        unsafe { caret.Collapse(ec, TF_ANCHOR_END)? };
        set_selection(ec, ctx, &caret)
    }

    /// Finalizes the composition in `ctx`, leaving its text in the document.
    fn end_composition(&self, ec: u32, ctx: &ITfContext) {
        let same_ctx = self.composition_ctx.borrow().as_ref() == Some(ctx);
        let composition = self.composition.borrow().clone();
        if let (true, Some(composition)) = (same_ctx, composition) {
            unsafe {
                if let Ok(range) = composition.GetRange() {
                    clear_attribute(ec, ctx, &range);
                    if let Ok(caret) = range.Clone() {
                        if caret.Collapse(ec, TF_ANCHOR_END).is_ok() {
                            let _ = set_selection(ec, ctx, &caret);
                        }
                    }
                }
                let _ = composition.EndComposition(ec);
            }
            self.release_composition();
        }
    }

    /// Ends any active composition asynchronously (focus moved elsewhere).
    fn terminate_composition(this: &ComObject<Self>) {
        this.session.borrow_mut().clear();
        this.candidates.hide();
        let ctx = this.composition_ctx.borrow().clone();
        if let Some(ctx) = ctx {
            let svc = this.clone();
            let target = ctx.clone();
            let session = EditSession::create(move |ec| {
                svc.end_composition(ec, &target);
                Ok(())
            });
            Self::request_edit(this, &ctx, &session, false);
        }
    }

    fn apply_input_attribute(&self, ec: u32, ctx: &ITfContext, range: &ITfRange) {
        let atom = self.input_atom.get();
        if atom == 0 {
            return;
        }
        unsafe {
            if let Ok(prop) = ctx.GetProperty(&GUID_PROP_ATTRIBUTE) {
                let value = VARIANT::from(atom as i32);
                let _ = prop.SetValue(ec, range, &value);
            }
        }
    }

    fn update_candidates(&self, edit: Option<(u32, &ITfContext)>) {
        let (candidates, selected, mode, composing) = {
            let s = self.session.borrow();
            (
                s.candidates().to_vec(),
                s.selected_index(),
                s.mode(),
                !s.preedit().is_empty(),
            )
        };
        if !composing || candidates.is_empty() || !self.has_composition() {
            self.candidates.hide();
            return;
        }
        if let Some((ec, ctx)) = edit {
            if let Some(rect) = self.composition_rect(ec, ctx).or_else(caret_rect) {
                self.anchor.set(rect);
            }
        }
        self.candidates.set_candidates(candidates, selected, mode);
        self.candidates.show(self.anchor.get());
    }

    fn composition_rect(&self, ec: u32, ctx: &ITfContext) -> Option<RECT> {
        let composition = self.composition.borrow().clone()?;
        unsafe {
            let range = composition.GetRange().ok()?;
            let view = ctx.GetActiveView().ok()?;
            let mut rect = RECT::default();
            let mut clipped = BOOL(0);
            view.GetTextExt(ec, &range, &mut rect, &mut clipped).ok()?;
            (rect != RECT::default()).then_some(rect)
        }
    }

    fn on_candidate_clicked(this: &ComObject<Self>, index: usize) {
        let commit = this.session.borrow_mut().select_index(index);
        let ctx = this.composition_ctx.borrow().clone();
        if let Some(ctx) = ctx {
            Self::render(this, &ctx, commit, false);
        }
    }

    fn classify(&self, vk: u32, lparam: LPARAM) -> KeyAction {
        let down = |key: VIRTUAL_KEY| unsafe { GetKeyState(key.0 as i32) } < 0;
        let shift = down(VK_SHIFT);
        let ctrl = down(VK_CONTROL);
        let alt = down(VK_MENU);
        let win = down(VK_LWIN) || down(VK_RWIN);
        let key = VIRTUAL_KEY(vk as u16);

        if shift && !ctrl && !alt && !win {
            let mode = match key {
                VK_F6 => Some(InputMode::Latin),
                VK_F7 => Some(InputMode::Chagatai),
                VK_F8 => Some(InputMode::Ottoman),
                VK_F9 => Some(InputMode::Gokturk),
                _ => None,
            };
            if let Some(mode) = mode {
                return KeyAction::SetMode(mode);
            }
        }
        if ctrl && shift && !alt && !win && vk == u32::from(b'M') {
            return KeyAction::CycleMode;
        }
        if matches!(
            key,
            VK_SHIFT
                | VK_LSHIFT
                | VK_RSHIFT
                | VK_CONTROL
                | VK_LCONTROL
                | VK_RCONTROL
                | VK_MENU
                | VK_LMENU
                | VK_RMENU
                | VK_LWIN
                | VK_RWIN
                | VK_CAPITAL
                | VK_NUMLOCK
                | VK_SCROLL
        ) {
            return KeyAction::Pass;
        }

        let (mode, composing, candidate_count) = {
            let s = self.session.borrow();
            (s.mode(), !s.preedit().is_empty(), s.candidates().len())
        };

        // Application shortcuts (Ctrl+C, Alt+Tab, AltGr symbols...) always reach the app.
        if ctrl || alt || win {
            return if composing {
                KeyAction::CommitAndPass
            } else {
                KeyAction::Pass
            };
        }
        if mode == InputMode::Latin {
            return KeyAction::Pass;
        }

        if composing {
            match key {
                VK_ESCAPE => return KeyAction::Cancel,
                VK_BACK => return KeyAction::Backspace,
                VK_DOWN => return KeyAction::MoveSelection(1),
                VK_UP => return KeyAction::MoveSelection(-1),
                VK_TAB | VK_RETURN => return KeyAction::CommitPlain,
                VK_LEFT | VK_RIGHT | VK_HOME | VK_END | VK_PRIOR | VK_NEXT | VK_DELETE
                | VK_INSERT => return KeyAction::CommitAndPass,
                _ => {}
            }
        }

        if key == VK_SPACE {
            return if mode == InputMode::Gokturk || composing {
                KeyAction::Space
            } else {
                KeyAction::Pass
            };
        }

        let text = translate_key(vk, lparam);
        let mut chars = text.chars();
        let single = match (chars.next(), chars.next()) {
            (Some(c), None) => Some(c),
            _ => None,
        };

        if composing {
            if let Some(digit @ '1'..='9') = single {
                let index = digit as usize - '1' as usize;
                if index < candidate_count {
                    return KeyAction::SelectNumber(index);
                }
            }
        }
        if !text.is_empty() && text.chars().all(char::is_alphabetic) {
            return KeyAction::Compose(text);
        }
        if composing {
            if single.is_some_and(|c| COMMIT_PUNCTUATION.contains(c)) {
                return KeyAction::CommitWith(text);
            }
            return KeyAction::CommitAndPass;
        }
        KeyAction::Pass
    }

    /// Applies a key press. Returns whether the key was consumed.
    fn handle_key(this: &ComObject<Self>, ctx: &ITfContext, vk: u32, lparam: LPARAM) -> bool {
        let action = this.classify(vk, lparam);
        let mut eaten = true;
        let commit = match action {
            KeyAction::Pass => return false,
            KeyAction::SetMode(mode) => {
                Self::apply_mode(this, mode, Some(ctx));
                return true;
            }
            KeyAction::CycleMode => {
                let mode = next_mode(this.current_mode());
                Self::apply_mode(this, mode, Some(ctx));
                return true;
            }
            KeyAction::MoveSelection(delta) => {
                let selected = {
                    let mut s = this.session.borrow_mut();
                    s.move_selection(delta);
                    s.selected_index()
                };
                this.candidates.set_selected(selected);
                return true;
            }
            KeyAction::Cancel => {
                this.session.borrow_mut().clear();
                String::new()
            }
            KeyAction::Backspace => {
                this.session.borrow_mut().backspace();
                String::new()
            }
            KeyAction::CommitPlain => {
                let mut s = this.session.borrow_mut();
                s.commit_raw()
            }
            KeyAction::SelectNumber(index) => {
                let mut s = this.session.borrow_mut();
                s.select_index(index)
            }
            KeyAction::Space => {
                let mut s = this.session.borrow_mut();
                let separator = if s.mode() == InputMode::Gokturk {
                    ORKHON_SEPARATOR
                } else {
                    " "
                };
                let mut text = if s.preedit().is_empty() {
                    String::new()
                } else {
                    s.commit_raw()
                };
                text.push_str(separator);
                text
            }
            KeyAction::Compose(text) => {
                this.session.borrow_mut().push_str(&text);
                String::new()
            }
            KeyAction::CommitWith(suffix) => {
                let mut s = this.session.borrow_mut();
                let mut text = s.commit_raw();
                text.push_str(&suffix);
                text
            }
            KeyAction::CommitAndPass => {
                eaten = false;
                let mut s = this.session.borrow_mut();
                s.commit_raw()
            }
        };
        Self::render(this, ctx, commit, true);
        eaten
    }
}

fn translate_key(vk: u32, lparam: LPARAM) -> String {
    let mut state = [0u8; 256];
    if unsafe { GetKeyboardState(&mut state) }.is_err() {
        return String::new();
    }
    let scan = ((lparam.0 >> 16) & 0xFF) as u32;
    let mut buf = [0u16; 8];
    // Flag 0x4: do not change the keyboard (dead key) state.
    let n = unsafe { ToUnicodeEx(vk, scan, &state, &mut buf, 0x4, Some(GetKeyboardLayout(0))) };
    if n <= 0 {
        return String::new();
    }
    let text = String::from_utf16_lossy(&buf[..n as usize]);
    if text.chars().any(char::is_control) {
        String::new()
    } else {
        text
    }
}

fn set_selection(ec: u32, ctx: &ITfContext, range: &ITfRange) -> Result<()> {
    let selection = TF_SELECTION {
        range: ManuallyDrop::new(Some(range.clone())),
        style: TF_SELECTIONSTYLE {
            ase: TF_AE_NONE,
            fInterimChar: false.into(),
        },
    };
    let result = unsafe { ctx.SetSelection(ec, std::slice::from_ref(&selection)) };
    drop(ManuallyDrop::into_inner(selection.range));
    result
}

fn insert_at_selection(ec: u32, ctx: &ITfContext, text: &[u16]) -> Result<()> {
    let insert: ITfInsertAtSelection = ctx.cast()?;
    let range =
        unsafe { insert.InsertTextAtSelection(ec, INSERT_TEXT_AT_SELECTION_FLAGS(0), text)? };
    unsafe { range.Collapse(ec, TF_ANCHOR_END)? };
    set_selection(ec, ctx, &range)
}

fn clear_attribute(ec: u32, ctx: &ITfContext, range: &ITfRange) {
    unsafe {
        if let Ok(prop) = ctx.GetProperty(&GUID_PROP_ATTRIBUTE) {
            let _ = prop.Clear(ec, range);
        }
    }
}

fn caret_rect() -> Option<RECT> {
    let mut info = GUITHREADINFO {
        cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetGUIThreadInfo(0, &mut info) }.ok()?;
    if info.hwndCaret.is_invalid() {
        return None;
    }
    let rc = info.rcCaret;
    let mut points = [
        POINT {
            x: rc.left,
            y: rc.top,
        },
        POINT {
            x: rc.right,
            y: rc.bottom,
        },
    ];
    unsafe { MapWindowPoints(Some(info.hwndCaret), None, &mut points) };
    Some(RECT {
        left: points[0].x,
        top: points[0].y,
        right: points[1].x,
        bottom: points[1].y,
    })
}

/// Password fields and read-only/empty contexts disable the keyboard compartments.
fn is_keyboard_disabled(ctx: &ITfContext) -> bool {
    let Ok(compartments) = ctx.cast::<ITfCompartmentMgr>() else {
        return false;
    };
    [
        GUID_COMPARTMENT_KEYBOARD_DISABLED,
        GUID_COMPARTMENT_EMPTYCONTEXT,
    ]
    .iter()
    .any(|guid| unsafe {
        compartments
            .GetCompartment(guid)
            .and_then(|c| c.GetValue())
            .ok()
            .and_then(|v| i32::try_from(&v).ok())
            .is_some_and(|v| v != 0)
    })
}

impl ITfTextInputProcessor_Impl for TextService_Impl {
    fn Activate(&self, ptim: Ref<ITfThreadMgr>, tid: u32) -> Result<()> {
        self.ActivateEx(ptim, tid, 0)
    }

    fn Deactivate(&self) -> Result<()> {
        let this = self.to_object();
        let client = self.client_id.get();

        let ctx = self.composition_ctx.borrow().clone();
        if let Some(ctx) = ctx {
            let svc = this.clone();
            let target = ctx.clone();
            let session = EditSession::create(move |ec| {
                svc.end_composition(ec, &target);
                Ok(())
            });
            let _ = unsafe { ctx.RequestEditSession(client, &session, flags(true)) };
        }
        self.release_composition();
        self.session.borrow_mut().clear();
        self.candidates.set_click_handler(None);
        self.candidates.destroy();

        let thread_mgr = self.thread_mgr.borrow_mut().take();
        let button = self.langbar.borrow_mut().take();
        if let Some(button) = &button {
            button.detach();
        }
        if let Some(thread_mgr) = thread_mgr {
            unsafe {
                if let (Some(button), Ok(items)) = (&button, thread_mgr.cast::<ITfLangBarItemMgr>())
                {
                    let item: ITfLangBarItemButton = button.to_interface();
                    let _ = items.RemoveItem(&item);
                }
                if self.key_sink_advised.replace(false) {
                    if let Ok(keystrokes) = thread_mgr.cast::<ITfKeystrokeMgr>() {
                        let _ = keystrokes.UnadviseKeyEventSink(client);
                    }
                }
                let cookie = self.thread_mgr_cookie.replace(INVALID_COOKIE);
                if cookie != INVALID_COOKIE {
                    if let Ok(source) = thread_mgr.cast::<ITfSource>() {
                        let _ = source.UnadviseSink(cookie);
                    }
                }
            }
        }
        self.client_id.set(0);
        Ok(())
    }
}

impl ITfTextInputProcessorEx_Impl for TextService_Impl {
    fn ActivateEx(&self, ptim: Ref<ITfThreadMgr>, tid: u32, _dwflags: u32) -> Result<()> {
        let this = self.to_object();
        let thread_mgr = ptim.ok()?.clone();
        *self.thread_mgr.borrow_mut() = Some(thread_mgr.clone());
        self.client_id.set(tid);
        if let Some(mode) = load_saved_mode() {
            self.session.borrow_mut().set_mode(mode);
        }
        // Warm the embedded lexicons so the first keystroke stays sub-millisecond.
        let _ = bitig_core::lexicon::bank();

        let setup = || -> Result<()> {
            let source: ITfSource = thread_mgr.cast()?;
            let sink: ITfThreadMgrEventSink = this.to_interface();
            let cookie = unsafe { source.AdviseSink(&ITfThreadMgrEventSink::IID, &sink)? };
            self.thread_mgr_cookie.set(cookie);

            let keystrokes: ITfKeystrokeMgr = thread_mgr.cast()?;
            let key_sink: ITfKeyEventSink = this.to_interface();
            unsafe { keystrokes.AdviseKeyEventSink(tid, &key_sink, true)? };
            self.key_sink_advised.set(true);

            let categories: ITfCategoryMgr =
                unsafe { CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)? };
            let atom = unsafe { categories.RegisterGUID(&GUID_BITIG_DISPLAY_ATTRIBUTE_INPUT)? };
            self.input_atom.set(atom);
            Ok(())
        };
        if let Err(err) = setup() {
            let _ = ITfTextInputProcessor_Impl::Deactivate(self);
            return Err(err);
        }

        // The taskbar mode indicator is optional (e.g. unavailable on secure desktops).
        if let Ok(items) = thread_mgr.cast::<ITfLangBarItemMgr>() {
            let button = ComObject::new(LangBarButton::new(this.clone()));
            let item: ITfLangBarItemButton = button.to_interface();
            if unsafe { items.AddItem(&item) }.is_ok() {
                *self.langbar.borrow_mut() = Some(button);
            } else {
                button.detach();
            }
        }

        let svc = this.clone();
        self.candidates
            .set_click_handler(Some(Rc::new(move |index| {
                TextService::on_candidate_clicked(&svc, index)
            })));
        Ok(())
    }
}

impl ITfThreadMgrEventSink_Impl for TextService_Impl {
    fn OnInitDocumentMgr(&self, _pdim: Ref<ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnUninitDocumentMgr(&self, _pdim: Ref<ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnSetFocus(
        &self,
        _focus: Ref<ITfDocumentMgr>,
        _previous: Ref<ITfDocumentMgr>,
    ) -> Result<()> {
        let this = self.to_object();
        TextService::terminate_composition(&this);
        self.sync_saved_mode();
        Ok(())
    }

    fn OnPushContext(&self, _pic: Ref<ITfContext>) -> Result<()> {
        Ok(())
    }

    fn OnPopContext(&self, _pic: Ref<ITfContext>) -> Result<()> {
        Ok(())
    }
}

impl ITfKeyEventSink_Impl for TextService_Impl {
    fn OnSetFocus(&self, fforeground: BOOL) -> Result<()> {
        if fforeground.as_bool() {
            self.sync_saved_mode();
        }
        Ok(())
    }

    fn OnTestKeyDown(&self, pic: Ref<ITfContext>, wparam: WPARAM, lparam: LPARAM) -> Result<BOOL> {
        let Ok(ctx) = pic.ok() else {
            return Ok(false.into());
        };
        if is_keyboard_disabled(ctx) {
            return Ok(false.into());
        }
        Ok((self.classify(wparam.0 as u32, lparam) != KeyAction::Pass).into())
    }

    fn OnTestKeyUp(&self, _pic: Ref<ITfContext>, _wparam: WPARAM, _lparam: LPARAM) -> Result<BOOL> {
        Ok(false.into())
    }

    fn OnKeyDown(&self, pic: Ref<ITfContext>, wparam: WPARAM, lparam: LPARAM) -> Result<BOOL> {
        let Ok(ctx) = pic.ok() else {
            return Ok(false.into());
        };
        if is_keyboard_disabled(ctx) {
            return Ok(false.into());
        }
        let this = self.to_object();
        Ok(TextService::handle_key(&this, ctx, wparam.0 as u32, lparam).into())
    }

    fn OnKeyUp(&self, _pic: Ref<ITfContext>, _wparam: WPARAM, _lparam: LPARAM) -> Result<BOOL> {
        Ok(false.into())
    }

    fn OnPreservedKey(&self, _pic: Ref<ITfContext>, _rguid: *const GUID) -> Result<BOOL> {
        Ok(false.into())
    }
}

impl ITfCompositionSink_Impl for TextService_Impl {
    fn OnCompositionTerminated(
        &self,
        ecwrite: u32,
        _pcomposition: Ref<ITfComposition>,
    ) -> Result<()> {
        let ctx = self.composition_ctx.borrow().clone();
        let composition = self.composition.borrow().clone();
        if let (Some(ctx), Some(composition)) = (ctx, composition) {
            if let Ok(range) = unsafe { composition.GetRange() } {
                clear_attribute(ecwrite, &ctx, &range);
            }
        }
        self.release_composition();
        self.session.borrow_mut().clear();
        self.candidates.hide();
        Ok(())
    }
}

impl ITfDisplayAttributeProvider_Impl for TextService_Impl {
    fn EnumDisplayAttributeInfo(&self) -> Result<IEnumTfDisplayAttributeInfo> {
        Ok(EnumDisplayAttributeInfo::create())
    }

    fn GetDisplayAttributeInfo(&self, guid: *const GUID) -> Result<ITfDisplayAttributeInfo> {
        if !guid.is_null() && unsafe { *guid } == GUID_BITIG_DISPLAY_ATTRIBUTE_INPUT {
            Ok(DisplayAttributeInfo.into())
        } else {
            Err(E_INVALIDARG.into())
        }
    }
}
