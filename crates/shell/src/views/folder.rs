//! Thư mục ghim và trang đổi tên nhỏ.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::rect;

const COLS: usize = 4;
const TILE_W: f32 = 86.0;
const TILE_H: f32 = 88.0;

pub fn size(st: &State, ctx: Ctx, w: &What) -> (f32, f32) {
    match w {
        What::Folder(id) => {
            let n = st.folders.folder.iter().find(|f| f.id == *id).map_or(1, |f| f.apps.len().max(1));
            let rows = n.div_ceil(COLS) as f32;
            (COLS as f32 * TILE_W + 24.0, (38.0 + (rows * TILE_H).min(ctx.h - 76.0) + 22.0).min(ctx.h - 24.0))
        }
        What::RenameFolder(_) => (390.0f32.min(ctx.w - 24.0), 142.0),
        _ => (300.0, 200.0),
    }
}

pub fn draw(ui: &mut Ui, w: &What) {
    match w {
        What::Folder(id) => draw_folder(ui, id),
        What::RenameFolder(id) => draw_rename(ui, id),
        _ => {}
    }
}

fn draw_folder(ui: &mut Ui, id: &str) {
    let Some(folder) = ui.st.folders.folder.iter().find(|f| f.id == id) else { return };
    let mut a = ui.p.area().inset(12.0, 12.0);
    ui.text(&folder.name, a.cut_top(26.0), 15.0, 600, ui.c.text);
    a.cut_top(4.0);
    ui.out.body = Some((a, folder.apps.len().div_ceil(COLS).max(1) as f32 * TILE_H));
}

pub fn body(ui: &mut Ui, id: &str) {
    let Some(folder) = ui.st.folders.folder.iter().find(|f| f.id == id) else { return };
    let app_menu = if folder.places.contains(&smooth_core::tasks::FolderPlace::Bar) { Menu::App } else { Menu::StartApp };
    let mut area = ui.p.area();
    for row in folder.apps.chunks(COLS) {
        let cells = area.cut_top(TILE_H).columns(COLS, 0.0);
        for (app, r) in row.iter().zip(cells) {
            let r = r.inset(2.0, 2.0);
            let name = ui.st.app_name(app);
            let s = ui.spot(r, &name, 14.0, Act::App(app.clone()));
            s.alt = Act::Open(What::Menu(app_menu(app.clone())));
            ui.picture(&IconRef::App(ui.st.icon_key(app)), rect(r.cx() - 18.0, r.y + 8.0, 36.0, 36.0));
            ui.center(&name, rect(r.x + 3.0, r.bottom() - 28.0, r.w - 6.0, 22.0), 10.0, 400, ui.c.text);
            if let Some(task) = ui.st.tasks.iter().find(|t| t.id == *app).filter(|t| !t.windows.is_empty()) {
                let color = if ui.st.alert(task) { ui.c.warn } else { ui.c.accent };
                ui.p.fill(rect(r.cx() - 3.0, r.y + 49.0, 6.0, 3.0), 1.5, color);
            }
        }
    }
}

fn draw_rename(ui: &mut Ui, id: &str) {
    let mut area = ui.p.area().inset(18.0, 16.0);
    ui.text(tr("Folder name"), area.cut_top(24.0), 14.0, 600, ui.c.text);
    let field = area.cut_top(42.0).inset(0.0, 3.0);
    ui.field(field, Field::FolderName, tr("Folder name"), None, 13.0);
    let button = rect(area.right() - 96.0, area.bottom() - 34.0, 96.0, 32.0);
    ui.button(button, None, tr("Save"), Kind::Primary, Act::SaveFolderName(id.into()));
}
