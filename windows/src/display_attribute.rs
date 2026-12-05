//! Display attribute (dotted underline) for the Latin preedit while composing.

use std::cell::Cell;

use windows::core::{implement, Error, Result, BSTR, GUID};
use windows::Win32::Foundation::{E_INVALIDARG, E_NOTIMPL, S_FALSE};
use windows::Win32::UI::TextServices::{
    IEnumTfDisplayAttributeInfo, IEnumTfDisplayAttributeInfo_Impl, ITfDisplayAttributeInfo,
    ITfDisplayAttributeInfo_Impl, TF_ATTR_INPUT, TF_CT_NONE, TF_DISPLAYATTRIBUTE, TF_LS_DOT,
};

use crate::globals::GUID_BITIG_DISPLAY_ATTRIBUTE_INPUT;

const ATTRIBUTE_COUNT: u32 = 1;

fn input_attribute() -> TF_DISPLAYATTRIBUTE {
    let mut da = TF_DISPLAYATTRIBUTE::default();
    da.crText.r#type = TF_CT_NONE;
    da.crBk.r#type = TF_CT_NONE;
    da.lsStyle = TF_LS_DOT;
    da.fBoldLine = false.into();
    da.crLine.r#type = TF_CT_NONE;
    da.bAttr = TF_ATTR_INPUT;
    da
}

#[implement(ITfDisplayAttributeInfo)]
pub struct DisplayAttributeInfo;

impl ITfDisplayAttributeInfo_Impl for DisplayAttributeInfo_Impl {
    fn GetGUID(&self) -> Result<GUID> {
        Ok(GUID_BITIG_DISPLAY_ATTRIBUTE_INPUT)
    }

    fn GetDescription(&self) -> Result<BSTR> {
        Ok(BSTR::from("Bitig Input"))
    }

    fn GetAttributeInfo(&self, pda: *mut TF_DISPLAYATTRIBUTE) -> Result<()> {
        if pda.is_null() {
            return Err(E_INVALIDARG.into());
        }
        unsafe { pda.write(input_attribute()) };
        Ok(())
    }

    fn SetAttributeInfo(&self, _pda: *const TF_DISPLAYATTRIBUTE) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn Reset(&self) -> Result<()> {
        Ok(())
    }
}

#[implement(IEnumTfDisplayAttributeInfo)]
pub struct EnumDisplayAttributeInfo {
    index: Cell<u32>,
}

impl EnumDisplayAttributeInfo {
    pub fn create() -> IEnumTfDisplayAttributeInfo {
        EnumDisplayAttributeInfo {
            index: Cell::new(0),
        }
        .into()
    }
}

impl IEnumTfDisplayAttributeInfo_Impl for EnumDisplayAttributeInfo_Impl {
    fn Clone(&self) -> Result<IEnumTfDisplayAttributeInfo> {
        Ok(EnumDisplayAttributeInfo {
            index: Cell::new(self.index.get()),
        }
        .into())
    }

    fn Next(
        &self,
        ulcount: u32,
        rginfo: *mut Option<ITfDisplayAttributeInfo>,
        pcfetched: *mut u32,
    ) -> Result<()> {
        if ulcount > 0 && rginfo.is_null() {
            return Err(E_INVALIDARG.into());
        }
        let mut fetched = 0u32;
        while fetched < ulcount && self.index.get() < ATTRIBUTE_COUNT {
            let info: ITfDisplayAttributeInfo = DisplayAttributeInfo.into();
            unsafe { rginfo.add(fetched as usize).write(Some(info)) };
            fetched += 1;
            self.index.set(self.index.get() + 1);
        }
        if !pcfetched.is_null() {
            unsafe { pcfetched.write(fetched) };
        }
        if fetched == ulcount {
            Ok(())
        } else {
            Err(Error::from_hresult(S_FALSE))
        }
    }

    fn Reset(&self) -> Result<()> {
        self.index.set(0);
        Ok(())
    }

    fn Skip(&self, ulcount: u32) -> Result<()> {
        let remaining = ATTRIBUTE_COUNT - self.index.get();
        if ulcount > remaining {
            self.index.set(ATTRIBUTE_COUNT);
            return Err(Error::from_hresult(S_FALSE));
        }
        self.index.set(self.index.get() + ulcount);
        Ok(())
    }
}
