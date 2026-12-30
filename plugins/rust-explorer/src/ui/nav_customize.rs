//! Sidebar visibility is separate from pins and drives: hiding a row never deletes,
//! unmaps, renames, unpins or otherwise changes the object it opens.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use std::{collections::BTreeSet, fs, io, io::Write};

thread_local! {
    static HIDDEN: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
    static FOOTER_HOT: Cell<bool> = const { Cell::new(false) };
}

fn section_key(section: Section) -> &'static str {
    match section { Section::Quick => "quick", Section::Drives => "drives", Section::Devices => "devices", Section::Network => "network" }
}
fn group_key(section: Section) -> String { format!("section:{}", section_key(section)) }
fn row_key(section: Section, it: &NavItem) -> String {
    if it.sec.is_some() { return group_key(section); }
    // Same path can appear in both pinned and labelled lists. The normal row
    // and the optional OneDrive shortcut are also independent.
    let role = if it.glyph == FAVORITE_GLYPH { "favorite" } else if it.glyph == ONEDRIVE_GLYPH { "onedrive" } else { "item" };
    format!("row:{}:{}:{}", section_key(section), role, it.path.to_string_lossy().to_lowercase())
}

fn keys(rows: &[NavItem]) -> impl Iterator<Item = (Section, String)> + '_ {
    let mut section = Section::Quick;
    rows.iter().map(move |it| {
        if let Some(s) = it.sec { section = s; }
        (section, row_key(section, it))
    })
}

fn mask_of(rows: &[NavItem], hidden: &BTreeSet<String>) -> Vec<bool> {
    if hidden.is_empty() { return vec![true; rows.len()]; }
    keys(rows).map(|(section, key)| !hidden.contains(&group_key(section)) && !hidden.contains(&key)).collect()
}

pub(super) fn mask(rows: &[NavItem]) -> Vec<bool> { HIDDEN.with_borrow(|hidden| mask_of(rows, hidden)) }

fn file() -> io::Result<PathBuf> {
    let appdata = env::var_os("APPDATA").filter(|p| !p.is_empty()).ok_or(io::ErrorKind::NotFound)?;
    Ok(PathBuf::from(appdata).join(r"rust-explorer\sidebar-hidden-v1.txt"))
}
fn decode(s: &str) -> BTreeSet<String> {
    s.lines().filter(|s| s.starts_with("section:") || s.starts_with("row:")).map(str::to_owned).collect()
}
fn read(file: &Path) -> io::Result<BTreeSet<String>> {
    match fs::read_to_string(file) {
        Ok(s) => Ok(decode(&s)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(BTreeSet::new()),
        Err(e) => Err(e),
    }
}
pub(super) fn reload() -> bool {
    let Ok(next) = file().and_then(|p| read(&p)) else { return false; };
    HIDDEN.with_borrow_mut(|old| if *old == next { false } else { *old = next; true })
}

fn set_hidden(key: Option<&str>, hide: bool) -> io::Result<()> {
    let file = file()?;
    let _guard = pins::EditLock::named(r"Local\WinRust.RustExplorer.SidebarVisibility")?;
    let mut hidden = read(&file)?;
    if let Some(key) = key {
        if hide { hidden.insert(key.into()); } else { hidden.remove(key); }
    } else { hidden.clear(); }
    fs::create_dir_all(file.parent().ok_or(io::ErrorKind::NotFound)?)?;
    let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
    let result = (|| {
        let mut out = fs::File::create(&tmp)?;
        for entry in &hidden { writeln!(out, "{entry}")?; }
        drop(out);
        fs::rename(&tmp, &file)
    })();
    if result.is_err() { let _ = fs::remove_file(tmp); }
    result?;
    HIDDEN.set(hidden);
    Ok(())
}

unsafe fn edit(h: HWND, key: Option<&str>, hide: bool) {
    match set_hidden(key, hide) {
        Ok(()) => {
            cancel_nav_drag();
            NAVHOT.set(-1);
            nav_scroll(h, 0);
            nav_dirty();
            let message = pins::changed_msg();
            if message != 0 { PostMessageW(HWND_BROADCAST, message, 0, 0); }
        }
        Err(e) => {
            MessageBoxW(GetParent(h), w(&e.to_string()).as_ptr(), w(settings_label()).as_ptr(), MB_OK | MB_ICONERROR);
        }
    }
}

fn settings_label() -> &'static str {
    t!("Настроить панель", "Customize sidebar", ar: "تخصيص الشريط الجانبي", ja: "サイドバーをカスタマイズ", pt: "Personalizar painel", zh: "自定义侧栏", es: "Personalizar panel", de: "Seitenleiste anpassen", fr: "Personnaliser le volet", tr: "Kenar çubuğunu özelleştir", tw: "自訂側欄", ko: "사이드바 사용자 지정", uk: "Налаштувати панель", pl: "Dostosuj panel")
}
fn reset_label() -> &'static str {
    t!("Показать всё", "Show all", ar: "إظهار الكل", ja: "すべて表示", pt: "Mostrar tudo", zh: "显示全部", es: "Mostrar todo", de: "Alles anzeigen", fr: "Tout afficher", tr: "Tümünü göster", tw: "顯示全部", ko: "모두 표시", uk: "Показати все", pl: "Pokaż wszystko")
}

pub(super) fn view_height(height: i32) -> i32 {
    if height >= sc(72) { height - sc(40) } else { height }
}

pub(super) fn footer_at(h: HWND, y: i32) -> bool {
    if h.is_null() || y < 0 { return false; }
    let mut r = RECT::default();
    unsafe { GetClientRect(h, &mut r); }
    y >= view_height(r.bottom) && y < r.bottom
}

pub(super) unsafe fn hover_footer(h: HWND, hot: bool) {
    if FOOTER_HOT.replace(hot) != hot { InvalidateRect(h, ptr::null(), 0); }
}
pub(super) unsafe fn paint_footer(dc: HDC, area: &RECT, f_txt: HFONT, f_glyph: HFONT) {
    let top = view_height(area.bottom);
    if top == area.bottom { return; }
    fill(dc, rc(sc(12), top, area.right - sc(12), top + 1), pal().line, 0);
    if FOOTER_HOT.get() { fill(dc, rc(sc(8), top + sc(3), area.right - sc(8), area.bottom - sc(3)), pal().hover, sc(8)); }
    SelectObject(dc, f_glyph);
    text(dc, "\u{E713}", rc(sc(18), top + 1, sc(48), area.bottom), pal().dim, DT_CENTER);
    SelectObject(dc, f_txt);
    text(dc, settings_label(), rc(sc(52), top + 1, area.right - sc(12), area.bottom), pal().text, DT_LEFT);
}
pub(super) fn pin_rect(right: i32, top: i32, bottom: i32) -> RECT {
    rc(right - sc(30), top, right - sc(6), bottom)
}

pub(super) unsafe fn click_pin(h: HWND, x: i32, y: i32) -> bool {
    let mut cr = RECT::default();
    GetClientRect(h, &mut cr);
    let right = cr.right - sc(8) - nav_bar::room(&cr);
    let target = nav_pins::NAV.with_borrow(|rows| {
        let (i, _, _) = pane_rows(rows, view_height(cr.bottom), NAVSCROLL.get()).find(|(_, it, top)| {
            it.sec.is_none() && !it.path.as_os_str().is_empty() && inside(&pin_rect(right, *top, *top + sc(compact::cur().nav_row)), x, y)
        })?;
        let key = keys(rows).nth(i)?.1;
        Some((i, key))
    });
    let Some((i, key)) = target else { return false; };
    // Only the visible hover control is an action; other clicks still open rows.
    if NAVHOT.get() != i as i32 { return false; }
    edit(h, Some(&key), true);
    true
}

pub(super) unsafe fn open_menu(h: HWND) {
    reload();
    let (rows, _) = nav_sections::nav_rows(true);
    let choices = keys(&rows).collect::<Vec<_>>();
    let hidden = HIDDEN.with_borrow(Clone::clone);
    let m = CreatePopupMenu();
    if m.is_null() { return; }
    menu::item_off(m, 0, "", settings_label());
    menu::sep(m);
    for (i, (it, (section, key))) in rows.iter().zip(&choices).enumerate() {
        let group = it.sec.is_some();
        if group && i != 0 { menu::sep(m); }
        let title = if group { it.title.clone() } else { format!("    {}", it.title) };
        let shown = !hidden.contains(key);
        if !group && hidden.contains(&group_key(*section)) {
            menu::item_off(m, i + 1, "", &title);
        } else {
            menu::item(m, i + 1, "", &title, shown);
        }
    }
    menu::sep(m);
    let reset = choices.len() + 1;
    menu::item(m, reset, "\u{E72C}", reset_label(), false);
    let mut cr = RECT::default();
    GetClientRect(h, &mut cr);
    let mut at = POINT { x: sc(8), y: view_height(cr.bottom) };
    ClientToScreen(h, &mut at);
    let id = menu::track_at(GetParent(h), m, Some(at));
    if id == reset as i32 { edit(h, None, false); }
    else if id > 0 {
        if let Some((section, key)) = choices.get(id as usize - 1) {
            if key == &group_key(*section) || !hidden.contains(&group_key(*section)) {
                edit(h, Some(key), !hidden.contains(key));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(path: &str, sec: Option<Section>) -> NavItem { NavItem { title: String::new(), path: path.into(), glyph: "", cap: None, sec } }
    #[test]
    fn sidebar_visibility_keeps_independent_items_and_sections() {
        let rows = [row("", Some(Section::Quick)), row("::home", None), row("", Some(Section::Drives)), row("C:\\", None), row("", Some(Section::Network)), row("::mapdrive", None)];
        let mut hidden = decode("section:network\nrow:quick:item:::home\n");
        assert_eq!(mask_of(&rows, &hidden), [true, false, true, true, false, false]);
        hidden.remove("section:network");
        assert_eq!(mask_of(&rows, &hidden), [true, false, true, true, true, true]);
        hidden.clear();
        assert_eq!(mask_of(&rows, &hidden), [true; 6]);
    }
}
