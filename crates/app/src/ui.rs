//! ウィンドウの描画。Slint の Fluent スタイル（M3〜M5 の UI）と同じ配色・寸法で描く。
//!
//! 行の内容は非同期タスク（`job.rs`）が [`UiHandle`] 経由で書き換え、描画は毎フレームそれを読む。

use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock},
};

use eframe::egui::{
    self, Align, Color32, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Frame, Id,
    Label, Layout, Rect, Response, RichText, ScrollArea, Sense, Spinner, Stroke, StrokeKind,
    TextStyle, Theme, Ui, ViewportCommand, WindowLevel, collapsing_header::CollapsingState, emath,
    pos2, scroll_area::ScrollBarVisibility, vec2,
};

use cloudedit_core::provider::ProviderId;
use cloudedit_i18n::t;

use crate::{
    accounts::{AccountView, Accounts, BackupView, LanguageView, Owner},
    cloud, gui,
    job::{Action, DetailKind, Jobs, View},
};

const PADDING: f32 = 12.0;
const SPACING: f32 = 8.0;
pub const WIDTH: f32 = 440.0;
pub const MIN_WIDTH: f32 = 340.0;

/// 文字の大きさ。Slint の既定（12px）と、ファイル名（14px）。
const TEXT_SIZE: f32 = 12.0;
const NAME_SIZE: f32 = 14.0;

/// 行の一覧。どのスレッドからでも書き換えられ、書き換えると再描画する。
#[derive(Clone)]
pub struct UiHandle {
    ctx: egui::Context,
    state: Arc<Mutex<Rows>>,
}

#[derive(Default)]
struct Rows {
    rows: Vec<(i32, View)>,
    /// 最後の行が消えた。
    quit: bool,
    /// アカウント欄を開くよう求められた（別のインスタンスから、または起動時）。
    open_accounts: bool,
}

impl UiHandle {
    pub fn new(ctx: egui::Context) -> Self {
        Self {
            ctx,
            state: Arc::default(),
        }
    }

    pub fn push(&self, id: i32, view: View) {
        self.edit(|s| s.rows.push((id, view)));
    }

    pub fn set(&self, id: i32, view: View) {
        self.edit(|s| {
            if let Some((_, row)) = s.rows.iter_mut().find(|(i, _)| *i == id) {
                *row = view;
            }
        });
    }

    /// 行を消す。最後の 1 行だったらアプリを終了する。
    pub fn remove(&self, id: i32) {
        self.edit(|s| {
            s.rows.retain(|(i, _)| *i != id);
            if s.rows.is_empty() {
                s.quit = true;
            }
        });
    }

    pub fn open_accounts(&self) {
        self.edit(|s| s.open_accounts = true);
    }

    fn take_open_accounts(&self) -> bool {
        std::mem::take(&mut self.state.lock().unwrap().open_accounts)
    }

    /// ウィンドウを前に出す（別のインスタンスからファイルを受け取ったときや、タブが閉じられて
    /// 保存か破棄を選んでもらうとき）。
    pub fn bring_to_front(&self) {
        self.ctx
            .send_viewport_cmd(ViewportCommand::Minimized(false));
        self.ctx.send_viewport_cmd(ViewportCommand::Focus);
    }

    fn edit(&self, f: impl FnOnce(&mut Rows)) {
        f(&mut self.state.lock().unwrap());
        self.ctx.request_repaint();
    }

    fn snapshot(&self) -> (Vec<(i32, View)>, bool) {
        let s = self.state.lock().unwrap();
        (s.rows.clone(), s.quit)
    }
}

pub struct App {
    handle: UiHandle,
    jobs: Jobs,
    accounts: Accounts,
    /// アカウント欄を開いている。
    show_accounts: bool,
    pinned: bool,
    notice: String,
    /// 編集中に閉じようとして、一度警告した。
    warned: bool,
    /// 内容に合わせて最後に設定したウィンドウの高さ。
    fitted_height: f32,
}

impl App {
    pub fn new(handle: UiHandle, jobs: Jobs, accounts: Accounts) -> Self {
        Self {
            handle,
            jobs,
            accounts,
            show_accounts: false,
            pinned: false,
            notice: String::new(),
            warned: false,
            fitted_height: 0.0,
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.handle.take_open_accounts() && !self.show_accounts {
            self.show_accounts = true;
            self.accounts.refresh();
        }
        let (rows, quit) = self.handle.snapshot();
        // アカウント欄を開いている間は、ファイルの行がなくなっても閉じない。
        if quit && !self.show_accounts {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            let active = rows.iter().any(|(_, v)| v.active);
            if active && !self.warned {
                self.warned = true;
                self.notice = t!("notice-close-while-editing");
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            }
        }
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let pal = Palette::of(ui.visuals().dark_mode);
        let (rows, _) = self.handle.snapshot();
        let max_height = ctx
            .input(|i| i.viewport().monitor_size)
            .map_or(800.0, |s| s.y * 0.8)
            - PADDING * 2.0;

        // 欄を開くアニメの間は、ウィンドウの高さが内容に 1 フレーム遅れて付いてくるので、
        // そのままだとスクロールバーが出てしまう。高さが追いつくまでは隠す。
        let openness =
            ctx.animate_bool_responsive(Id::unique("accounts-toggle"), self.show_accounts);
        let resizing = (0.0 < openness && openness < 1.0)
            || ctx.content_rect().height() + 0.5 < self.fitted_height;

        let mut actions = Vec::new();
        let content_height = egui::CentralPanel::default()
            .frame(Frame::new().fill(pal.background).inner_margin(PADDING))
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .max_height(max_height)
                    .auto_shrink([false, true])
                    .scroll_bar_visibility(if resizing {
                        ScrollBarVisibility::AlwaysHidden
                    } else {
                        ScrollBarVisibility::VisibleWhenNeeded
                    })
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(SPACING, SPACING);
                        for (id, view) in &rows {
                            if let Some(action) = file_card(ui, &pal, *id, view) {
                                actions.push((*id, action));
                            }
                        }
                        if !self.notice.is_empty() {
                            ui.add(
                                Label::new(
                                    RichText::new(&self.notice).size(TEXT_SIZE).color(pal.error),
                                )
                                .wrap(),
                            );
                        }
                        self.footer(ui, &pal, rows.is_empty());
                        // 「設定」欄は、フッターの下に伸びるように開く。
                        let mut collapse = CollapsingState::load_with_default_open(
                            ui.ctx(),
                            Id::unique("accounts-card"),
                            false,
                        );
                        collapse.set_open(self.show_accounts);
                        collapse.show_body_unindented(ui, |ui| {
                            let action = accounts_card(
                                ui,
                                &pal,
                                &self.accounts.snapshot(),
                                self.accounts
                                    .can_choose_default()
                                    .then(|| self.accounts.default_provider()),
                                &self.accounts.backup(),
                                &self.accounts.language(),
                                rows.is_empty(),
                            );
                            match action {
                                Some(AccountAction::Login(id)) => self.accounts.login(id),
                                Some(AccountAction::Logout(id)) => self.accounts.logout(id),
                                Some(AccountAction::SetDefault(id)) => {
                                    self.accounts.set_default(id)
                                }
                                Some(AccountAction::OpenBackups) => self.accounts.open_backups(),
                                Some(AccountAction::OpenNotices) => self.accounts.open_notices(),
                                Some(AccountAction::ChangeBackups) => {
                                    self.accounts.change_backups(Owner::of(frame))
                                }
                                Some(AccountAction::SetLanguage(language)) => {
                                    self.accounts.set_language(language)
                                }
                                None => {}
                            }
                        });
                    })
                    .content_size
                    .y
                    .min(max_height)
            })
            .inner;

        for (id, action) in actions {
            self.jobs.send(id, action);
        }

        // 高さは内容に合わせ、下に余白を残さない。
        let height = (content_height + PADDING * 2.0).ceil();
        if (height - self.fitted_height).abs() > 0.5 {
            self.fitted_height = height;
            let width = ctx.content_rect().width();
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(vec2(MIN_WIDTH, height)));
            ctx.send_viewport_cmd(ViewportCommand::MaxInnerSize(vec2(f32::INFINITY, height)));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(width, height)));
        }
    }

    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        Palette::of(visuals.dark_mode)
            .background
            .to_normalized_gamma_f32()
    }
}

impl App {
    /// `no_rows` は編集中のファイルがないこと（アカウント欄を閉じたらウィンドウも閉じる）。
    fn footer(&mut self, ui: &mut Ui, pal: &Palette, no_rows: bool) {
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), CHECKBOX_SIZE),
            Layout::left_to_right(Align::Center),
            |ui| {
                let openness = ui
                    .ctx()
                    .animate_bool_responsive(Id::unique("accounts-toggle"), self.show_accounts);
                if disclosure(ui, pal, &t!("settings"), openness).clicked() {
                    self.show_accounts = !self.show_accounts;
                    if self.show_accounts {
                        self.accounts.refresh();
                    } else if no_rows {
                        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if checkbox(ui, pal, &mut self.pinned, &t!("always-on-top")).changed() {
                        ui.ctx()
                            .send_viewport_cmd(ViewportCommand::WindowLevel(if self.pinned {
                                WindowLevel::AlwaysOnTop
                            } else {
                                WindowLevel::Normal
                            }));
                    }
                });
            },
        );
    }
}

/// 開閉できる欄の見出し。文字の右に山形の印を付け、閉じているときは下向き、開くと上向きに回す。
/// `openness` は 0（閉じている）〜 1（開いている）。
fn disclosure(ui: &mut Ui, pal: &Palette, label: &str, openness: f32) -> Response {
    const ICON: f32 = 10.0;
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(TEXT_SIZE),
        Color32::PLACEHOLDER,
    );
    let size = vec2(galley.size().x + 6.0 + ICON, galley.size().y.max(ICON));
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::DisclosureTriangle, true, openness >= 0.5, label)
    });
    if ui.is_rect_visible(rect) {
        let color = if response.hovered() {
            pal.accent
        } else {
            pal.foreground
        };
        let painter = ui.painter();
        painter.galley(
            pos2(rect.left(), rect.center().y - galley.size().y / 2.0),
            galley,
            color,
        );
        let center = pos2(rect.right() - ICON / 2.0, rect.center().y);
        let rot = emath::Rot2::from_angle(std::f32::consts::PI * openness);
        let points = [vec2(-4.0, -2.0), vec2(0.0, 2.0), vec2(4.0, -2.0)]
            .map(|p| center + rot * p)
            .to_vec();
        painter.add(egui::Shape::line(points, Stroke::new(1.2, color)));
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

enum AccountAction {
    Login(ProviderId),
    Logout(ProviderId),
    SetDefault(ProviderId),
    OpenBackups,
    ChangeBackups,
    SetLanguage(Option<String>),
    OpenNotices,
}

/// 「設定」欄。`default` は既定のサービス（選べないときは `None`、まだ選んでいなければ `Some(None)`）。
/// `hint` なら、編集するファイルの開き方も案内する（ファイルを開かずに起動したとき）。
/// インストールした直後もこの欄が開くので、バックアップを作ることと、その場所もここで伝える。
fn accounts_card(
    ui: &mut Ui,
    pal: &Palette,
    accounts: &[AccountView],
    default: Option<Option<ProviderId>>,
    backup: &BackupView,
    language: &LanguageView,
    hint: bool,
) -> Option<AccountAction> {
    let mut action = None;
    let muted = pal.foreground.gamma_multiply(0.7);
    Frame::new()
        .fill(pal.card)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(8)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(10.0, SPACING);
            if hint {
                ui.add(
                    Label::new(
                        RichText::new(t!("hint-open-file"))
                            .size(TEXT_SIZE)
                            .color(pal.foreground),
                    )
                    .wrap(),
                );
            }
            if let Some(default) = default {
                section_title(ui, pal, &t!("default-service"));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(20.0, SPACING);
                    for id in accounts.iter().map(|v| v.id) {
                        let selected = default == Some(id);
                        if radio(ui, pal, selected, id.name()).clicked() && !selected {
                            action = Some(AccountAction::SetDefault(id));
                        }
                    }
                });
                ui.add(
                    Label::new(
                        RichText::new(t!("default-service-hint"))
                            .size(TEXT_SIZE)
                            .color(muted),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);
            }
            section_title(ui, pal, &t!("accounts"));
            for view in accounts {
                right_aligned_row(ui, ACCOUNT_ROW_HEIGHT, |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    if view.busy {
                        ui.add(Spinner::new().size(20.0).color(pal.accent));
                    } else if view.logged_in {
                        if button(ui, pal, &t!("button-logout"), false).clicked() {
                            action = Some(AccountAction::Logout(view.id));
                        }
                    } else if button(ui, pal, &t!("button-login"), true).clicked() {
                        action = Some(AccountAction::Login(view.id));
                    }
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.add(
                            Label::new(
                                RichText::new(view.id.name())
                                    .size(TEXT_SIZE)
                                    .family(semibold())
                                    .color(pal.foreground),
                            )
                            .truncate(),
                        );
                        let status = match (view.busy, view.logged_in, &view.user) {
                            (true, false, _) => t!("status-login-browser"),
                            (_, true, Some(user)) => user.clone(),
                            (_, true, None) => t!("logged-in"),
                            (_, false, _) => t!("logged-out"),
                        };
                        ui.add(
                            Label::new(RichText::new(status).size(TEXT_SIZE).color(muted))
                                .truncate(),
                        );
                    });
                });
                if let Some(error) = &view.error {
                    ui.add(
                        Label::new(RichText::new(error).size(TEXT_SIZE).color(pal.error)).wrap(),
                    );
                }
            }

            ui.add_space(4.0);
            section_title(ui, pal, &t!("backups"));
            ui.add(
                Label::new(
                    RichText::new(t!("backups-hint", count = gui::BACKUP_GENERATIONS))
                        .size(TEXT_SIZE)
                        .color(muted),
                )
                .wrap(),
            );
            if let Some(dir) = &backup.dir {
                right_aligned_row(ui, ACCOUNT_ROW_HEIGHT, |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    if button(ui, pal, &t!("button-change"), false).clicked() {
                        action = Some(AccountAction::ChangeBackups);
                    }
                    if button(ui, pal, &t!("button-open"), false).clicked() {
                        action = Some(AccountAction::OpenBackups);
                    }
                    // 長いパスは省略して表示し、マウスを乗せると全体を出す。
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(
                            Label::new(
                                RichText::new(cloud::display_path(dir))
                                    .size(TEXT_SIZE)
                                    .color(pal.foreground),
                            )
                            .truncate(),
                        )
                        .on_hover_text(dir.display().to_string());
                    });
                });
            }
            if let Some(note) = &backup.note {
                ui.add(Label::new(RichText::new(note).size(TEXT_SIZE).color(muted)).wrap());
            }
            if let Some(error) = &backup.error {
                ui.add(Label::new(RichText::new(error).size(TEXT_SIZE).color(pal.error)).wrap());
            }

            ui.add_space(4.0);
            section_title(ui, pal, &t!("language"));
            if let Some(choice) = language_dropdown(ui, pal, &language.choice) {
                action = Some(AccountAction::SetLanguage(choice));
            }
            ui.add_space(4.0);
            let notices = ui.add(
                Label::new(
                    RichText::new(t!("open-source-licenses"))
                        .size(TEXT_SIZE)
                        .color(muted)
                        .underline(),
                )
                .sense(Sense::click()),
            );
            if notices.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                action = Some(AccountAction::OpenNotices);
            }
            if let Some(error) = &language.error {
                ui.add(Label::new(RichText::new(error).size(TEXT_SIZE).color(pal.error)).wrap());
            }
        });
    action
}

/// 表示言語を選ぶドロップダウン。言語の名前はその言語で書く（読めない言語になっていても
/// 自分の言語を見つけられるように）。選び直したら、新しい選択を返す。
fn language_dropdown(
    ui: &mut Ui,
    pal: &Palette,
    current: &Option<String>,
) -> Option<Option<String>> {
    let system = t!(
        "language-system",
        language =
            cloudedit_i18n::language_name(cloudedit_i18n::system_language()).unwrap_or_default()
    );
    let mut options = vec![(None, system)];
    options.extend(
        cloudedit_i18n::languages().map(|(tag, name)| (Some(tag.to_owned()), name.to_owned())),
    );
    let selected = options
        .iter()
        .find(|(tag, _)| tag == current)
        .map_or_else(|| options[0].1.clone(), |(_, name)| name.clone());
    let mut chosen = None;
    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        for (state, fill) in [
            (&mut visuals.widgets.inactive, pal.control),
            (&mut visuals.widgets.hovered, pal.control_hover),
            (&mut visuals.widgets.active, pal.control_pressed),
            (&mut visuals.widgets.open, pal.control_pressed),
        ] {
            state.weak_bg_fill = fill;
            state.bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0, pal.control_border.edge);
            state.fg_stroke.color = pal.foreground;
            state.corner_radius = 4.into();
            state.expansion = 0.0;
        }
        visuals.selection.bg_fill = pal.accent.gamma_multiply(0.35);
        visuals.selection.stroke.color = pal.foreground;
        visuals.window_fill = pal.card;
        visuals.window_stroke = Stroke::new(1.0, pal.border);
        ui.spacing_mut().interact_size.y = BUTTON_HEIGHT;
        ui.spacing_mut().button_padding = vec2(12.0, 6.0);
        egui::ComboBox::from_id_salt("language")
            .selected_text(RichText::new(selected).size(TEXT_SIZE))
            .width(220.0)
            // 既定の高さでは、すべての言語が入りきらない。
            .height(300.0)
            .show_ui(ui, |ui| {
                for (tag, name) in &options {
                    let label = RichText::new(name).size(TEXT_SIZE);
                    if ui.selectable_label(tag == current, label).clicked() && tag != current {
                        chosen = Some(tag.clone());
                    }
                }
            });
    });
    chosen
}

fn section_title(ui: &mut Ui, pal: &Palette, text: &str) {
    ui.label(
        RichText::new(text)
            .size(NAME_SIZE)
            .family(semibold())
            .color(pal.foreground),
    );
}

/// Fluent のラジオボタン（チェックボックスと同じ大きさ・配色の丸）。
fn radio(ui: &mut Ui, pal: &Palette, selected: bool, label: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(TEXT_SIZE),
        Color32::PLACEHOLDER,
    );
    let size = vec2(
        CHECKBOX_SIZE + 8.0 + galley.size().x,
        galley.size().y.max(CHECKBOX_SIZE),
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let pressed = response.is_pointer_button_down_on();
        let hovered = response.hovered();
        let center = pos2(rect.left() + CHECKBOX_SIZE / 2.0, rect.center().y);
        let radius = CHECKBOX_SIZE / 2.0;
        if selected {
            let fill = match (pressed, hovered) {
                (true, _) => pal.accent.gamma_multiply(0.8),
                (_, true) => pal.accent.gamma_multiply(0.9),
                _ => pal.accent,
            };
            painter.circle_filled(center, radius, fill);
            // ホバー中は内側の丸を少し大きくする（Fluent の動き）。
            let dot = if hovered && !pressed { 4.5 } else { 4.0 };
            painter.circle_filled(center, dot, pal.on_accent);
        } else {
            let (fill, stroke) = match (pressed, hovered) {
                (true, _) => (pal.checkbox_pressed, pal.checkbox_border_pressed),
                (_, true) => (pal.checkbox_hover, pal.checkbox_border),
                _ => (pal.checkbox, pal.checkbox_border),
            };
            painter.circle(center, radius - 0.5, fill, Stroke::new(1.0, stroke));
        }
        painter.galley(
            pos2(
                rect.left() + CHECKBOX_SIZE + 8.0,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            pal.foreground,
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// アカウント欄の 1 行（サービス名とアカウントの 2 行の文字、右にボタン）の高さ。
const ACCOUNT_ROW_HEIGHT: f32 = 36.0;

/// ファイル 1 つ分のカード。押された操作を返す。
fn file_card(ui: &mut Ui, pal: &Palette, id: i32, view: &View) -> Option<Action> {
    let mut action = None;
    Frame::new()
        .fill(pal.card)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(8)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(10.0, SPACING);

            ui.horizontal(|ui| {
                let spinner = if view.busy { 20.0 + 10.0 } else { 0.0 };
                let badge = (!view.service.is_empty()).then(|| badge_galley(ui, pal, view.service));
                let badge_width = badge
                    .as_ref()
                    .map_or(0.0, |g| g.size().x + BADGE_PADDING.x * 2.0 + 10.0);
                let text_width = ui.available_width() - spinner - badge_width;
                ui.vertical(|ui| {
                    ui.set_width(text_width);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let name = hover_text(
                        ui,
                        Id::unique(("file-name", id)),
                        view.openable,
                        |hovered| {
                            RichText::new(&view.name)
                                .size(NAME_SIZE)
                                .family(semibold())
                                .color(if hovered { pal.accent } else { pal.foreground })
                        },
                    );
                    if name.clicked() {
                        action = Some(Action::Open);
                    }
                    ui.add(
                        Label::new(
                            RichText::new(&view.status)
                                .size(TEXT_SIZE)
                                .color(pal.foreground.gamma_multiply(0.7)),
                        )
                        .truncate(),
                    );
                });
                if let Some(galley) = badge {
                    paint_badge(ui, pal, galley);
                }
                if view.busy {
                    ui.add(Spinner::new().size(20.0).color(pal.accent));
                }
            });

            if !view.detail.is_empty() {
                let color = match view.detail_kind {
                    DetailKind::Error => pal.error,
                    DetailKind::Warning => pal.warning,
                    DetailKind::None => pal.foreground.gamma_multiply(0.7),
                };
                ui.add(Label::new(RichText::new(&view.detail).size(TEXT_SIZE).color(color)).wrap());
            }

            for row in button_rows(ui, &view.buttons) {
                right_aligned_row(ui, BUTTON_HEIGHT, |ui| {
                    ui.spacing_mut().item_spacing.x = BUTTON_SPACING;
                    for (label, a, primary) in row {
                        if button(ui, pal, label, *primary).clicked() {
                            action = Some(*a);
                        }
                    }
                });
            }
        });
    action
}

/// サービス名のバッジの文字の大きさと、文字の周りの余白。
const BADGE_TEXT_SIZE: f32 = 11.0;
const BADGE_PADDING: egui::Vec2 = vec2(6.0, 2.0);

fn badge_galley(ui: &Ui, pal: &Palette, text: &str) -> Arc<egui::Galley> {
    ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::proportional(BADGE_TEXT_SIZE),
        pal.foreground.gamma_multiply(0.7),
    )
}

/// 編集に使っているサービスを示す小さな枠付きの文字。
fn paint_badge(ui: &mut Ui, pal: &Palette, galley: Arc<egui::Galley>) {
    let (rect, _) = ui.allocate_exact_size(galley.size() + BADGE_PADDING * 2.0, Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        4,
        pal.background,
        Stroke::new(1.0, pal.border),
        StrokeKind::Inside,
    );
    painter.galley(rect.min + BADGE_PADDING, galley, pal.foreground);
}

/// 右寄せの 1 行。`with_layout` だと残りの高さを全部使ってしまうので、高さを決めて置く。
fn right_aligned_row(ui: &mut Ui, height: f32, add_contents: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), height),
        Layout::right_to_left(Align::Center),
        add_contents,
    );
}

/// クリックできる文字（省略表示つき）。ホバー中は色を変える（色は `text` が決める）。
fn hover_text(ui: &mut Ui, id: Id, enabled: bool, text: impl FnOnce(bool) -> RichText) -> Response {
    let was_hovered = enabled && ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.add(Label::new(text(was_hovered)).sense(sense).truncate());
    if !enabled {
        return response;
    }
    let hovered = response.hovered();
    if hovered != was_hovered {
        ui.data_mut(|d| d.insert_temp(id, hovered));
        ui.ctx().request_repaint();
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

const BUTTON_HEIGHT: f32 = 32.0;
const BUTTON_SPACING: f32 = 6.0;

/// 行のボタンを、右から詰めて行に分ける。1 行に入りきらなければ、はみ出した分を上の行に回す
/// （訳の長い言語や狭いウィンドウでも、主ボタンは右下に残る）。行は上から順に、各行のボタンは
/// 右から順に返す（右寄せのレイアウトに足す順）。
fn button_rows<'a, T>(
    ui: &Ui,
    buttons: &'a [(String, T, bool)],
) -> Vec<Vec<&'a (String, T, bool)>> {
    let available = ui.available_width();
    let mut rows: Vec<Vec<&(String, T, bool)>> = Vec::new();
    let mut used = 0.0;
    for b in buttons.iter().rev() {
        let width = button_size(ui, &b.0).x;
        match rows.last_mut() {
            Some(row) if used + BUTTON_SPACING + width <= available => {
                used += BUTTON_SPACING + width;
                row.push(b);
            }
            _ => {
                used = width;
                rows.push(vec![b]);
            }
        }
    }
    rows.reverse();
    rows
}

fn button_size(ui: &Ui, label: &str) -> egui::Vec2 {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(TEXT_SIZE),
        Color32::PLACEHOLDER,
    );
    vec2((galley.size().x + 24.0).max(32.0), BUTTON_HEIGHT)
}

/// Fluent のボタン（Slint の `Button` と同じ寸法: 高さ 32px、左右の余白 12px、角丸 4px）。
fn button(ui: &mut Ui, pal: &Palette, label: &str, primary: bool) -> Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(TEXT_SIZE),
        Color32::PLACEHOLDER,
    );
    let size = button_size(ui, label);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let pressed = response.is_pointer_button_down_on();
        let hovered = response.hovered();
        let (fill, border, text) = if primary {
            let fill = match (pressed, hovered) {
                (true, _) => pal.accent.gamma_multiply(0.8),
                (_, true) => pal.accent.gamma_multiply(0.9),
                _ => pal.accent,
            };
            let text = if pressed {
                pal.on_accent_pressed
            } else {
                pal.on_accent
            };
            (fill, pal.accent_border, text)
        } else {
            let fill = match (pressed, hovered) {
                (true, _) => pal.control_pressed,
                (_, true) => pal.control_hover,
                _ => pal.control,
            };
            let text = if pressed {
                pal.foreground_pressed
            } else {
                pal.foreground
            };
            (fill, pal.control_border, text)
        };
        let painter = ui.painter();
        painter.rect_filled(rect, 4, fill);
        border.paint(ui, rect, 4.0);
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, text);
    }
    response
}

const CHECKBOX_SIZE: f32 = 18.0;

/// Fluent のチェックボックス（Slint の `CheckBox` と同じ寸法: 18px の四角、角丸 2px、文字との間 12px）。
fn checkbox(ui: &mut Ui, pal: &Palette, checked: &mut bool, label: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(TEXT_SIZE),
        Color32::PLACEHOLDER,
    );
    let size = vec2(
        CHECKBOX_SIZE + 12.0 + galley.size().x,
        galley.size().y.max(CHECKBOX_SIZE),
    );
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *checked = !*checked;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let pressed = response.is_pointer_button_down_on();
        let hovered = response.hovered();
        let check = Rect::from_min_size(
            pos2(rect.left(), rect.center().y - CHECKBOX_SIZE / 2.0),
            vec2(CHECKBOX_SIZE, CHECKBOX_SIZE),
        );
        if *checked {
            let fill = match (pressed, hovered) {
                (true, _) => pal.accent.gamma_multiply(0.8),
                (_, true) => pal.accent.gamma_multiply(0.9),
                _ => pal.accent,
            };
            painter.rect_filled(check, 2, fill);
            // Slint のチェックマーク（11×8 の SVG を幅 12px で中央に置いたもの）。
            let p = |x: f32, y: f32| check.min + vec2(x, y);
            painter.line(
                vec![p(3.6, 9.0), p(6.8, 12.3), p(13.4, 5.7)],
                Stroke::new(1.1, pal.on_accent),
            );
        } else {
            let (fill, stroke) = match (pressed, hovered) {
                (true, _) => (pal.checkbox_pressed, pal.checkbox_border_pressed),
                (_, true) => (pal.checkbox_hover, pal.checkbox_border),
                _ => (pal.checkbox, pal.checkbox_border),
            };
            painter.rect(check, 2, fill, Stroke::new(1.0, stroke), StrokeKind::Inside);
        }
        painter.galley(
            pos2(
                check.right() + 12.0,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            pal.foreground,
        );
    }
    response
}

/// Slint の上から下へのグラデーションの枠線。`edge` を `top` 側（`false` なら下側）の 1px に、
/// 残りを `main` で描く。
#[derive(Clone, Copy)]
struct Border {
    main: Color32,
    edge: Color32,
    top: bool,
}

impl Border {
    fn paint(self, ui: &Ui, rect: Rect, radius: f32) {
        let painter = ui.painter();
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, self.main),
            StrokeKind::Inside,
        );
        let y = if self.top {
            rect.top() + 0.5
        } else {
            rect.bottom() - 0.5
        };
        painter.hline(
            (rect.left() + radius)..=(rect.right() - radius),
            y,
            Stroke::new(1.0, self.edge),
        );
    }
}

/// Slint の Fluent スタイルの配色（`widgets/fluent/styling.slint` の値）。
struct Palette {
    background: Color32,
    card: Color32,
    border: Color32,
    foreground: Color32,
    foreground_pressed: Color32,
    accent: Color32,
    accent_border: Border,
    on_accent: Color32,
    on_accent_pressed: Color32,
    control: Color32,
    control_hover: Color32,
    control_pressed: Color32,
    control_border: Border,
    checkbox: Color32,
    checkbox_hover: Color32,
    checkbox_pressed: Color32,
    checkbox_border: Color32,
    checkbox_border_pressed: Color32,
    warning: Color32,
    error: Color32,
}

/// `0xRRGGBBAA`
fn rgba(c: u32) -> Color32 {
    Color32::from_rgba_unmultiplied((c >> 24) as u8, (c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn rgb(c: u32) -> Color32 {
    rgba(c << 8 | 0xff)
}

impl Palette {
    fn of(dark: bool) -> Self {
        if dark {
            Self {
                background: rgb(0x1c1c1c),
                card: rgb(0x2c2c2c),
                border: rgba(0xffffff14),
                foreground: rgb(0xffffff),
                foreground_pressed: rgba(0xffffffc9),
                accent: accentify(rgb(0x60cdff)),
                accent_border: Border {
                    main: rgba(0xffffff14),
                    edge: rgba(0x00000024),
                    top: false,
                },
                on_accent: rgb(0x000000),
                on_accent_pressed: rgba(0x00000080),
                control: rgba(0xffffff0f),
                control_hover: rgba(0xffffff14),
                control_pressed: rgba(0xffffff08),
                control_border: Border {
                    main: rgba(0x00000012),
                    edge: rgba(0xffffff17),
                    top: true,
                },
                checkbox: rgba(0x0000001a),
                checkbox_hover: rgba(0xffffff0a),
                checkbox_pressed: rgba(0xffffff12),
                checkbox_border: rgba(0xffffff99),
                checkbox_border_pressed: rgba(0xffffff29),
                warning: rgb(0xf2c661),
                error: rgb(0xff9a8f),
            }
        } else {
            Self {
                background: rgb(0xfafafa),
                card: rgb(0xf0f0f0),
                border: rgba(0x00000073),
                foreground: rgba(0x000000e6),
                foreground_pressed: rgba(0x00000099),
                accent: accentify(rgb(0x005fb8)),
                accent_border: Border {
                    main: rgba(0xffffff14),
                    edge: rgba(0x00000066),
                    top: false,
                },
                on_accent: rgb(0xffffff),
                on_accent_pressed: rgba(0xffffffb3),
                control: rgba(0xffffffb3),
                control_hover: rgba(0xf9f9f980),
                control_pressed: rgba(0xf9f9f94d),
                control_border: Border {
                    main: rgba(0x0000000f),
                    edge: rgba(0x00000029),
                    top: false,
                },
                checkbox: rgba(0x00000005),
                checkbox_hover: rgba(0x0000000f),
                checkbox_pressed: rgba(0x00000017),
                checkbox_border: rgba(0x00000099),
                checkbox_border_pressed: rgba(0x00000038),
                warning: rgb(0x8a5300),
                error: rgb(0xc42b1c),
            }
        }
    }
}

/// Slint と同じく、既定の色の明るさのまま、Windows のアクセントカラーの色相と彩度にする（OKLCH）。
fn accentify(default: Color32) -> Color32 {
    static ACCENT: OnceLock<Option<[u8; 3]>> = OnceLock::new();
    let Some(accent) = *ACCENT.get_or_init(cloudedit_platform_windows::accent_color) else {
        return default;
    };
    let (lightness, _, _) = oklab([default.r(), default.g(), default.b()]);
    let (_, a, b) = oklab(accent);
    let [r, g, b] = from_oklab(lightness, a, b);
    Color32::from_rgb(r, g, b)
}

fn oklab([r, g, b]: [u8; 3]) -> (f32, f32, f32) {
    let lin = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (lin(r), lin(g), lin(b));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    (
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    )
}

fn from_oklab(lightness: f32, a: f32, b: f32) -> [u8; 3] {
    let l = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let srgb = |c: f32| {
        let c = if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        (c.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    [
        srgb(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s),
        srgb(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s),
        srgb(-0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s),
    ]
}

/// ファイル名に使う太字（Semibold）。
fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

/// 見た目の設定。ライト・ダークはシステムの設定に従う。
pub fn setup(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    for theme in [Theme::Light, Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            let pal = Palette::of(theme == Theme::Dark);
            style.text_styles = BTreeMap::from([
                (TextStyle::Small, FontId::proportional(TEXT_SIZE)),
                (TextStyle::Body, FontId::proportional(TEXT_SIZE)),
                (TextStyle::Button, FontId::proportional(TEXT_SIZE)),
                (TextStyle::Heading, FontId::proportional(NAME_SIZE)),
                (TextStyle::Monospace, FontId::monospace(TEXT_SIZE)),
            ]);
            style.interaction.selectable_labels = false;
            style.visuals.panel_fill = pal.background;
            style.visuals.override_text_color = Some(pal.foreground);
        });
    }
}

/// 表示言語に合わせてフォントを読み直す（言語を変えたとき）。
pub fn update_fonts(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
}

/// 表示言語の文字を描くフォント（名前, ファイル, 番号）の標準と Semibold。漢字の字形は言語ごとに
/// 違うので、表示言語のものだけを読む。ほかの言語の文字は OS のフォントで補われる。
fn cjk_fonts(language: &str) -> [(&'static str, &'static str, u32); 2] {
    match language {
        "ko" => [
            ("Malgun Gothic", "malgun.ttf", 0),
            ("Malgun Gothic Bold", "malgunbd.ttf", 0),
        ],
        "zh-TW" => [
            ("Microsoft JhengHei UI", "msjh.ttc", 1),
            ("Microsoft JhengHei UI Bold", "msjhbd.ttc", 1),
        ],
        _ => [
            ("Yu Gothic UI", "YuGothM.ttc", 1),
            ("Yu Gothic UI Semibold", "YuGothB.ttc", 2),
        ],
    }
}

/// Windows の Segoe UI と、表示言語の漢字・かな・ハングルのフォントを使う（見つからなければ
/// egui の既定と OS のフォントで代用）。
fn fonts() -> FontDefinitions {
    let [cjk, cjk_semibold] = cjk_fonts(cloudedit_i18n::language());
    let mut defs = FontDefinitions::default();
    let fallback = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut load = |faces: &[(&str, &str, u32)]| -> Vec<String> {
        let mut names = Vec::new();
        for &(name, file, index) in faces {
            if let Some(data) = system_font(file, index) {
                defs.font_data.insert(name.to_owned(), Arc::new(data));
                names.push(name.to_owned());
            }
        }
        names.extend(fallback.iter().cloned());
        names
    };
    let regular = load(&[("Segoe UI", "segoeui.ttf", 0), cjk]);
    let semibold_faces = load(&[("Segoe UI Semibold", "seguisb.ttf", 0), cjk_semibold]);
    defs.families.insert(FontFamily::Proportional, regular);
    defs.families.insert(semibold(), semibold_faces);
    defs
}

fn system_font(file: &str, index: u32) -> Option<FontData> {
    let dir = std::env::var_os("WINDIR")?;
    let bytes = std::fs::read(PathBuf::from(dir).join("Fonts").join(file)).ok()?;
    Some(FontData::from_blob(Arc::new(bytes), index))
}
