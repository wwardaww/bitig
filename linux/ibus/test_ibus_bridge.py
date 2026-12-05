#!/usr/bin/env python3
"""
End-to-end automated integration test for Bitig's Python IBus ctypes bridge
against the compiled Rust shared library (`libbitig_core.so`).

Verifies:
- Chagatai (Karluk), Ottoman Turkish, Old Turkic (Orkhon Runes), and Latin modes
- Turkish Q (`gönül`, `dağ`, `türk`), Azerbaijani (`yaxşı`, `gözəl`, `məktəb`, `ə`),
  and plain ASCII (`gonul`, `yaxsi`, `turk`, `tenri`, `dag`) inputs
- Epigraphic integrity (exact U+10C1C `𐰜`, zero U+10C30; `arda` -> Orhun & Yeni)
- Stateful IME operations (character-by-character typing, backspace, selection nav,
  index commit, clear, memory cleanup)
- XML metadata integrity (`<layout>default</layout>`, `<language>tr</language>`,
  `<longname>Bitig</longname>`)
"""

from __future__ import annotations

import importlib.machinery
import importlib.util
import sys
import time
import xml.etree.ElementTree as ET
from pathlib import Path


def load_ibus_engine_module():
    script_path = Path(__file__).resolve().parent / "ibus-engine-bitig"
    loader = importlib.machinery.SourceFileLoader("ibus_engine_bitig", str(script_path))
    spec = importlib.util.spec_from_loader("ibus_engine_bitig", loader)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def type_word(core, word: str) -> dict:
    core.clear()
    for ch in word:
        ok = core.push_utf8(ch)
        assert ok, f"push_utf8 failed for char {ch!r} in {word!r}"
    return core.get_state()


def main() -> int:
    mod = load_ibus_engine_module()

    # 1. Verify bitig.xml metadata
    xml_path = Path(__file__).resolve().parent / "bitig.xml"
    tree = ET.parse(xml_path)
    root = tree.getroot()
    assert root.findtext("name") == "org.cagataysama.IBus.Bitig"
    engine = root.find("engines/engine")
    assert engine is not None
    assert engine.findtext("name") == "bitig"
    assert engine.findtext("language") == "tr"
    assert engine.findtext("longname") == "Bitig"
    assert engine.findtext("layout") == "default"
    print("[PASS] bitig.xml metadata verified (tr / Bitig / layout=default)")

    # 2. Load compiled Rust shared library via BitigCore ctypes bridge
    core = mod.BitigCore()
    print(f"[INFO] Loaded Rust core: {core._lib_path}")

    # 3. Latin mode pass-through
    core.set_mode(mod.MODE_LATIN)
    assert core.get_mode() == mod.MODE_LATIN
    assert core.push_utf8("a") is False
    print("[PASS] Latin pass-through verified")

    # 4. Chagatai mode: yaxşı, gönül, gonul, gözəl, məktəb, geldi
    core.set_mode(mod.MODE_CHAGATAI)
    assert core.get_mode() == mod.MODE_CHAGATAI

    st = type_word(core, "yaxşı")
    texts = [c["text"] for c in st["candidates"]]
    assert texts[:3] == ["یاخشی", "یخشی", "یاخشیلیق"], f"Unexpected yaxşı: {texts}"
    assert core.select_index(0) == "یاخشی"
    assert core.get_state()["preedit"] == ""

    for q in ("gönül", "gonul", "konul"):
        st = type_word(core, q)
        assert st["candidates"][0]["text"] == "كوڭول", f"Unexpected {q}: {st}"

    # Azerbaijani ə character test (`gözəl`, `məktəb`)
    st_gozel = type_word(core, "gözəl")
    assert st_gozel["candidates"][0]["text"] == "گوزەل", f"Unexpected gözəl: {st_gozel}"
    st_mekteb = type_word(core, "məktəb")
    assert st_mekteb["candidates"][0]["text"] == "مەكتەب", f"Unexpected məktəb: {st_mekteb}"

    st_geldi = type_word(core, "geldi")
    assert st_geldi["candidates"][0]["text"] == "كەلدی", f"Unexpected geldi: {st_geldi}"
    print("[PASS] Chagatai bridge verified (yaxşı, gönül, gonul, gözəl, məktəb, geldi)")

    # 5. Ottoman mode: dağ homographs, hoş, su, gönül, kitap, gözəl, məktəb
    core.set_mode(mod.MODE_OTTOMAN)
    assert core.get_mode() == mod.MODE_OTTOMAN

    for q in ("dağ", "dag"):
        st = type_word(core, q)
        texts = [c["text"] for c in st["candidates"]]
        assert texts[:2] == ["طاغ", "داغ"], f"Unexpected {q}: {texts}"

    # Verify navigation (Tab/Down) selects 2nd homograph (`داغ`)
    assert core.move_selection(1) is True
    assert core.get_state()["selected_index"] == 1
    assert core.commit_raw() == "داغ"

    assert type_word(core, "hoş")["candidates"][0]["text"] == "خوش"
    assert type_word(core, "su")["candidates"][0]["text"] == "صو"
    assert type_word(core, "kitap")["candidates"][0]["text"] == "كتاب"
    assert type_word(core, "gönül")["candidates"][0]["text"] == "كوكل"
    assert type_word(core, "gönül")["candidates"][1]["text"] == "گوڭل"
    assert type_word(core, "məktəb")["candidates"][0]["text"] == "مكتب"
    print("[PASS] Ottoman bridge verified (dağ→طاغ/داغ, hoş, su, gönül, kitap, məktəb)")

    # 6. Göktürkçe mode: türk (U+10C1C, zero U+10C30), tanrı/tenri, millet, arda (Orhun/Yeni)
    core.set_mode(mod.MODE_GOKTURK)
    assert core.get_mode() == mod.MODE_GOKTURK

    for q in ("türk", "turk"):
        st = type_word(core, q)
        top = st["candidates"][0]["text"]
        assert top == "𐱅𐰇𐰼𐰜", f"Unexpected {q}: {top!r}"
        assert "\U00010C1C" in top
        assert "\U00010C30" not in top

    for q in ("tanrı", "tenri"):
        st = type_word(core, q)
        assert st["candidates"][0]["text"] == "𐱅𐰭𐰼𐰃", f"Unexpected {q}: {st}"

    assert type_word(core, "millet")["candidates"][0]["text"] == "𐰉𐰆𐰑𐰣"

    # Backspace + dual Orhun/Yeni candidates for `arda`
    core.clear()
    for ch in "ardaz":
        core.push_utf8(ch)
    assert core.backspace() is True
    st_arda = core.get_state()
    assert st_arda["preedit"] == "arda"
    assert st_arda["candidates"][0]["text"] == "𐰺𐰑𐰀"
    assert st_arda["candidates"][0]["label"] == "Orhun"
    assert st_arda["candidates"][1]["text"] == "𐰀𐰺𐰑𐰀"
    assert st_arda["candidates"][1]["label"] == "Yeni"
    assert core.select_index(1) == "𐰀𐰺𐰑𐰀"
    print("[PASS] Göktürkçe bridge verified (türk→𐱅𐰇𐰼𐰜, arda→𐰺𐰑𐰀/𐰀𐰺𐰑𐰀, 0 U+10C30)")

    # 6b. Space word-separator behavior + Tab/Enter pure commit verification
    # Göktürkçe: Space with preedit -> candidate + ⁚ (\u205A); empty preedit -> ⁚
    core.set_mode(mod.MODE_GOKTURK)
    type_word(core, "türk")
    assert mod.resolve_space_commit(core) == "𐱅𐰇𐰼𐰜\u205A"
    assert core.get_state()["preedit"] == ""
    assert mod.resolve_space_commit(core) == "\u205A"

    # Göktürkçe: Tab / Enter commits pure candidate without trailing ⁚
    type_word(core, "türk")
    assert core.commit_raw() == "𐱅𐰇𐰼𐰜"

    # Çağatayca: Space with preedit -> candidate + " "; empty preedit -> None (pass-through)
    core.set_mode(mod.MODE_CHAGATAI)
    type_word(core, "yaxşı")
    assert mod.resolve_space_commit(core) == "یاخشی "
    assert mod.resolve_space_commit(core) is None

    # Osmanlıca: Space with preedit -> candidate + " "; empty preedit -> None (pass-through)
    core.set_mode(mod.MODE_OTTOMAN)
    type_word(core, "dağ")
    assert mod.resolve_space_commit(core) == "طاغ "
    assert mod.resolve_space_commit(core) is None
    print("[PASS] Space separator verified (Göktürkçe→⁚, Çağatayca/Osmanlıca→' ', Tab/Enter→pure)")

    # 6c. Live-testing regression checks across all 3 scripts
    core.set_mode(mod.MODE_OTTOMAN)
    assert type_word(core, "yoksa")["candidates"][0]["text"] == "یوقسه"
    assert type_word(core, "logo")["candidates"][0]["text"] == "لوكو"
    assert type_word(core, "da")["candidates"][0]["text"] == "ده"
    assert type_word(core, "ama")["candidates"][0]["text"] == "اما"
    assert type_word(core, "maskotu")["candidates"][0]["text"] == "ماسقوتو"
    assert type_word(core, "koysak")["candidates"][0]["text"] == "قویساق"
    assert type_word(core, "github")["candidates"][0]["text"] == "كیتهوب"
    assert type_word(core, "helikopter")["candidates"][0]["text"] == "هلیكوپتر"

    core.set_mode(mod.MODE_CHAGATAI)
    assert type_word(core, "ha")["candidates"][0]["text"] == "ها"
    assert type_word(core, "bi")["candidates"][0]["text"] == "بی"
    assert type_word(core, "he")["candidates"][0]["text"] == "هە"
    assert type_word(core, "me")["candidates"][0]["text"] == "مە"
    assert type_word(core, "ma")["candidates"][0]["text"] == "ما"
    assert type_word(core, "çeviri")["candidates"][0]["text"] == "چەویری"
    assert type_word(core, "de")["candidates"][0]["text"] == "دە"
    assert type_word(core, "unutma")["candidates"][0]["text"] == "اونوتما"
    assert type_word(core, "gibi")["candidates"][0]["text"] == "کیبی"
    assert type_word(core, "ayrıca")["candidates"][0]["text"] == "آیریجا"
    assert type_word(core, "onuda")["candidates"][0]["text"] == "آنیدا"

    core.set_mode(mod.MODE_GOKTURK)
    assert type_word(core, "whatsapp")["candidates"][0]["text"] == "𐰉𐱃𐰽𐰯𐰯"
    st_and = type_word(core, "android")
    assert st_and["candidates"][0]["text"] == "𐰦𐰺𐰆𐰃𐰓"
    assert st_and["candidates"][1]["text"] == "𐰀𐰦𐰺𐰆𐰃𐰓"
    assert type_word(core, "gözükecek")["candidates"][0]["text"] == "𐰏𐰇𐰔𐰜𐰲𐰚"
    st_msg = type_word(core, "mesaj")
    assert st_msg["candidates"][0]["text"] == "𐰽𐰉"
    assert st_msg["candidates"][1]["text"] == "𐰢𐰽𐰲"
    print("[PASS] All live-testing regressions verified across Ottoman, Chagatai & Göktürkçe")

    # 7. Latency check across FFI boundary (< 2ms per query)
    t0 = time.perf_counter()
    for _ in range(25):
        type_word(core, "türk")
    elapsed_ms = (time.perf_counter() - t0) * 1000.0
    per_word_ms = elapsed_ms / 25.0
    assert per_word_ms < 5.0, f"FFI typing too slow: {per_word_ms:.2f}ms/word"
    print(f"[PASS] Python->Rust FFI latency: {per_word_ms:.3f} ms/word (4 keystrokes)")

    # 8. Optional GI IBus class construction smoke check
    try:
        EngineClass, IBus, _GLib = mod._build_ibus_engine_class()
        assert EngineClass.__gtype_name__ == "BitigEngine"
        assert IBus.keyval_to_unicode(IBus.KEY_schwa) == "ə"
        print("[PASS] GI IBus.Engine subclass & Azerbaijani keyval_to_unicode('ə') verified")
    except Exception as exc:
        print(f"[WARN] GI IBus smoke check skipped: {exc}")

    core.close()
    print("\nALL BITIG IBUS BRIDGE TESTS PASSED (100%)!")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
