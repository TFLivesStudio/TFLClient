//! Character Studio matching RC8 (`SkinStudio.tsx`, `skin-studio.css`):
//! - Segmented `Skins | Capas | Cuentas` and `Slim | Ancho` controls inside recessed `p.input`
//! - Radial gradient backdrop behind interactive perspective 3D character
//! - Dashed PNG dropzone wired to native file picker + live Slim/Wide toggle + Wave + Reset
use super::{Launcher, Page, SettingsTab};
use crate::backend::Command;
use crate::theme::Palette;
use crate::visual::{self, icon};
use gpui::{AnyElement, Context, FontWeight, SharedString, StyledImage, div, px, rgb, prelude::*};

impl Launcher {
    fn pick_skin_png(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let result = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Elegir skin PNG (64×64 o 64×32)".into()),
        });
        cx.spawn(async move |weak, cx| {
            if let Ok(Ok(Some(paths))) = result.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = weak.update(cx, |s, cx| {
                    s.send(Command::LoadLocalSkin(path), false);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn seg_btn(
        &self,
        cx: &Context<Self>,
        p: Palette,
        id: &'static str,
        label: impl Into<SharedString>,
        glyph: Option<&'static str>,
        active: bool,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let fg = if active { p.accent_fg } else { p.secondary };
        let base = if active {
            p.surface_accent(p.accent, true)
        } else {
            div().rounded(px(4.))
        };
        let mut el = base
            .id(SharedString::from(id))
            .h(px(28.))
            .px(px(12.))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(5.))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(fg))
            .cursor_pointer()
            .hover(move |s| if active { s.opacity(0.92) } else { s.bg(rgb(p.elevated)).text_color(rgb(p.text)) });
        if let Some(g) = glyph {
            el = el.child(icon(g, 13., fg));
        }
        el.child(label.into())
            .on_click(cx.listener(move |this, _, _, cx| {
                action(this, cx);
                cx.notify();
            }))
            .into_any_element()
    }

    pub(super) fn studio(&self, cx: &Context<Self>, p: Palette, height: f32, width: f32) -> AnyElement {
        let left = (width * 0.34).clamp(260., 400.);
        let tabs = p
            .surface(p.input, false)
            .p(px(3.))
            .flex()
            .items_center()
            .gap(px(3.))
            .child(self.seg_btn(cx, p, "studio-skins", self.t("Skins", "Skins"), None, self.studio_tab == 0, |s, _| {
                s.studio_tab = 0
            }))
            .child(self.seg_btn(cx, p, "studio-capes", self.t("Capas", "Capes"), None, self.studio_tab == 1, |s, _| {
                s.studio_tab = 1
            }))
            .child(self.seg_btn(
                cx,
                p,
                "studio-accounts",
                self.t("Cuentas", "Accounts"),
                Some("user"),
                self.studio_tab == 2,
                |s, _| s.studio_tab = 2,
            ));

        let stage_h = (height * 0.46).clamp(245., 340.);
        let char_h = (stage_h * 0.86).clamp(200., 295.);
        let char_w = char_h * (crate::character::CHAR_W as f32 / crate::character::CHAR_H as f32);

        let model = div()
            .id("studio-model")
            .relative()
            .w_full()
            .h(px(stage_h))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .overflow_hidden()
            .border_b_1()
            .border_color(rgb(p.border_subtle))
            .child(visual::studio_stage_glow(p.light))
            .child(
                div()
                    .absolute()
                    .top_3()
                    .left_3()
                    .text_size(px(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(p.secondary))
                    .child(self.t("Mi apariencia", "My appearance").to_uppercase()),
            )
            .child(
                div()
                    .relative()
                    .pt(px(14.))
                    .child(
                        gpui::img(self.character.studio_image.clone())
                            .h(px(char_h))
                            .w(px(char_w))
                            .object_fit(gpui::ObjectFit::Contain),
                    ),
            )
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|s, e: &gpui::MouseDownEvent, _, _| {
                    s.character.studio_start_drag(f32::from(e.position.x));
                }),
            )
            .on_mouse_move(cx.listener(|s, e: &gpui::MouseMoveEvent, _, cx| {
                if e.pressed_button == Some(gpui::MouseButton::Left) {
                    if s.character.studio_drag(f32::from(e.position.x)) {
                        cx.notify();
                    }
                } else {
                    s.character.studio_end_drag();
                }
            }))
            .on_mouse_up(
                gpui::MouseButton::Left,
                cx.listener(|s, _: &gpui::MouseUpEvent, _, cx| {
                    let dragged = s.character.studio_end_drag();
                    if !dragged {
                        s.character.studio_greet();
                        cx.notify();
                    }
                }),
            );

        let model_switch = p
            .surface(p.input, false)
            .p(px(3.))
            .flex()
            .items_center()
            .gap(px(2.))
            .child(self.seg_btn(cx, p, "studio-slim", self.t("Slim", "Slim"), None, self.character.slim, |s, _| {
                s.pending_slim = Some(true);
                let mut v = s.prefs.clone();
                v.slim_model = true;
                s.save(v);
            }))
            .child(self.seg_btn(cx, p, "studio-wide", self.t("Ancho", "Wide"), None, !self.character.slim, |s, _| {
                s.pending_slim = Some(false);
                let mut v = s.prefs.clone();
                v.slim_model = false;
                s.save(v);
            }));

        let controls = div()
            .p_3()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(model_switch)
            .child(
                div()
                    .flex()
                    .gap_1()
                    .child(self.control(
                        cx,
                        "studio-wave",
                        icon("hand", 14., p.text).into_any_element(),
                        false,
                        true,
                        |s, _| s.character.studio_greet(),
                    ))
                    .child(self.control(
                        cx,
                        "studio-flip",
                        icon("switch", 14., p.text).into_any_element(),
                        false,
                        true,
                        |s, _| s.character.studio_flip(),
                    )),
            );

        let reset_btn = div()
            .p_3()
            .child(
                p.surface(p.panel, false)
                    .id("reset-portrait")
                    .cursor_pointer()
                    .h(px(34.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .text_size(px(12.))
                    .text_color(rgb(p.secondary))
                    .hover(|s| s.text_color(rgb(p.text)).opacity(0.9))
                    .child(icon("refresh", 13., p.muted))
                    .child(self.t("Restaurar vista", "Reset view"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.character.studio_reset();
                        cx.notify();
                    })),
            );

        let wardrobe: AnyElement = match self.studio_tab {
            2 => {
                let mut list = div().flex().flex_col().gap_2();
                for name in &self.prefs.offline_accounts {
                    let is_active = self.microsoft.is_none() && self.prefs.username == *name;
                    let pick = name.clone();
                    list = list.child(
                        p.surface(p.panel, false)
                            .p_3()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(gpui::img(self.character.head.clone()).size(px(28.)))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .child(div().font_weight(FontWeight::BOLD).child(name.clone()))
                                    .child(p.muted(if is_active { "Activa · Offline" } else { "Offline" })),
                            )
                            .child(self.button(
                                cx,
                                format!("studio-acc-{name}"),
                                if is_active { "Activa" } else { "Usar" },
                                is_active,
                                !is_active && self.ready && !self.busy,
                                move |s, _| {
                                    let mut v = s.prefs.clone();
                                    v.username = pick.clone();
                                    s.save(v);
                                },
                            )),
                    );
                }
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .h(px(36.))
                            .flex()
                            .items_center()
                            .font_weight(FontWeight::BOLD)
                            .child(self.t("Mis cuentas", "My accounts")),
                    )
                    .child(list)
                    .child(self.button(
                        cx,
                        "studio-sessions",
                        self.t("Gestionar sesiones y Microsoft", "Manage sessions & Microsoft"),
                        false,
                        true,
                        |s, _| {
                            s.settings_tab = SettingsTab::Accounts;
                            s.choose(Page::Settings);
                        },
                    ))
                    .into_any_element()
            }
            1 => div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .h(px(36.))
                        .flex()
                        .items_center()
                        .font_weight(FontWeight::BOLD)
                        .child(self.t("Mis capas", "My capes")),
                )
                .child(
                    p.panel()
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .child(if self.character.has_cape() {
                                    self.t("Capa oficial detectada", "Official cape detected")
                                } else {
                                    self.t("Sin capa activa", "No active cape")
                                }),
                        )
                        .child(p.muted(if self.character.has_cape() {
                            self.t(
                                "Tu perfil tiene una capa oficial cargada. Gira el modelo 3D o pulsa el botón de voltear para verla en la espalda.",
                                "Your profile has an official cape loaded. Rotate the 3D model or flip it to inspect the back.",
                            )
                        } else if self.microsoft.is_some() {
                            self.t(
                                "Tu cuenta Microsoft no tiene una capa equipada actualmente.",
                                "Your Microsoft account has no cape equipped right now.",
                            )
                        } else {
                            self.t(
                                "Si tu nombre de usuario corresponde a una cuenta premium, la capa oficial se descarga automáticamente desde Mojang.",
                                "If your username matches a premium account, the official cape downloads automatically from Mojang.",
                            )
                        }))
                        .child(self.button(
                            cx,
                            "studio-flip-cape",
                            self.t("Ver espalda", "Show back"),
                            false,
                            true,
                            |s, _| s.character.studio_flip(),
                        )),
                )
                .into_any_element(),
            _ => {
                let mut cards = div().flex().flex_wrap().gap_3().child(
                    div()
                        .id("studio-upload-png")
                        .relative()
                        .w(px(136.))
                        .h(px(178.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_3()
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.85))
                        .child(visual::dashed_box(p.muted, 4.))
                        .child(
                            div()
                                .relative()
                                .size(px(48.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(visual::dashed_circle(48., p.muted))
                                .child(icon("plus", 22., p.muted)),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(rgb(p.secondary))
                                .child(self.t("Probar un PNG", "Try a PNG")),
                        )
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.pick_skin_png(cx);
                            cx.notify();
                        })),
                );

                let active_label = self
                    .local_skin_name
                    .clone()
                    .unwrap_or_else(|| self.account_name().to_owned());
                cards = cards.child(
                    p.surface_accent(p.panel, false)
                        .w(px(136.))
                        .h(px(178.))
                        .p_2()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_1()
                        .child(
                            gpui::img(self.character.home_image.clone())
                                .h(px(130.))
                                .w(px(100.))
                                .object_fit(gpui::ObjectFit::Contain),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::BOLD)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(active_label),
                        ),
                );

                if self.local_skin_name.is_some() {
                    cards = cards.child(self.button(
                        cx,
                        "studio-reset-skin",
                        self.t("Volver a skin por defecto", "Reset to default skin"),
                        false,
                        true,
                        |s, _| {
                            s.local_skin_name = None;
                            s.pending_clear_skin = true;
                        },
                    ));
                }

                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .h(px(36.))
                            .flex()
                            .items_center()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .child(self.t("Mis skins", "My skins")),
                    )
                    .child(cards)
                    .child(p.muted(self.t(
                        "Arrastra el modelo para girarlo o haz clic para saludar.",
                        "Drag the model to rotate it or click to wave.",
                    )))
                    .into_any_element()
            }
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p(px(20.))
            .bg(rgb(p.workspace))
            .border_1()
            .border_color(rgb(if p.pixel { p.frame.edge } else { p.border }))
            .rounded(px(if p.pixel { 0. } else { 6. }))
            .child(div().h(px(38.)).flex().items_center().child(tabs))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .gap(px(22.))
                    .child(
                        p.surface(p.workspace, false)
                            .w(px(left))
                            .h_full()
                            .min_h_0()
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .child(model)
                            .child(controls)
                            .child(div().flex_1())
                            .child(reset_btn),
                    )
                    .child(div().id("studio-wardrobe-scroll").flex_1().min_w_0().overflow_y_scroll().child(wardrobe)),
            )
            .into_any_element()
    }
}
