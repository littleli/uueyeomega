use crate::state::{Operation, RoomKey, State};
use rune::tok::type_;
use rune::{Color, Cx, El, FileDialogOptions, Tx, col, row, text};
use rune_kit::{
    Collapsible, ColorPicker, Hsv, Kit, NumberField, SegmentedControl, Select, SelectAppearance,
    SelectOption, Slider, Switch, TextInput,
};
use uueyeomega_core::{Theme, model::Command};
impl State {
    pub fn color(&self, n: usize) -> Color {
        rune::hex(
            self.palette[self.theme.id()]["tokens"][format!("tone-{n}")]
                .as_str()
                .expect("palette token"),
        )
        .expect("color")
    }
    pub fn radius(&self) -> f32 {
        if self.theme == Theme::Cyberpunk {
            2.
        } else {
            10.
        }
    }
    pub(crate) fn switch_style(&self) -> (Kit, Color) {
        let mut switch_kit = self.kit();
        let light_theme = self.theme == Theme::Pastel;
        switch_kit.c.layer_04 = rune::hex(if light_theme { "#65616c" } else { "#797383" }).unwrap();
        switch_kit.c.knob = rune::hex("#ffffff").unwrap();
        switch_kit.c.knob_on = rune::hex(if light_theme { "#ffffff" } else { "#241b30" }).unwrap();
        let switch_on = if light_theme {
            rune::hex("#65428f").unwrap()
        } else {
            self.color(34)
        };
        (switch_kit, switch_on)
    }
    pub fn kit(&self) -> Kit {
        let mut k = Kit::neutral(self.theme != Theme::Pastel);
        k.c.bg_base = self.color(26);
        k.c.bg_deep = self.color(31);
        k.c.bg_accent = self.color(34);
        k.c.border_focus = self.color(3);
        k.c.text_base = self.color(2);
        k.c.text_muted = self.color(19);
        k.c.border_base = self.color(32);
        k
    }
}
fn label(s: &State, value: impl Into<String>) -> El {
    text(value.into()).font(type_::LABEL).color(s.color(2))
}
fn muted(s: &State, value: impl Into<String>) -> El {
    text(value.into()).font(type_::LABEL).color(s.color(19))
}
static SAVE_ICON: rune::Icon = rune::Icon {
    name: "save-details",
    view: 16.,
    body: r#"<path d="M3 2h8l2 2v10H3zM5 2v4h5V2M5 14V9h6v5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#,
};
fn button(
    s: &State,
    key: impl Into<String>,
    title: impl Into<String>,
    enabled: bool,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let title = title.into();
    let key = key.into();
    let primary = key == "discover";
    let mut e = row()
        .key(key.clone())
        .role("button")
        .label(title.clone())
        .focusable(enabled)
        .aria_disabled(!enabled)
        .padding(10.)
        .radius(s.radius())
        .fill(s.color(11))
        .border(s.theme.border_width() as f32, s.color(10));
    e = e.gap(6.).center_y();
    let glyph = match key.as_str() {
        "detail-save" => Some(&SAVE_ICON),
        "detail-apply-scene" => Some(&rune_kit::glyphs::CARET_RIGHT),
        _ => None,
    };
    if let Some(glyph) = glyph {
        e = e.child(rune::icon(glyph, 14.).color(s.color(2)).a11y_hidden());
    }
    e = e.child(
        text(title)
            .font(type_::LABEL)
            .color(s.color(if primary { 21 } else { 2 })),
    );
    if primary && s.theme == Theme::NeonRetro {
        e = e.shadow(0., 14., rune::Color::srgba_u8(255, 114, 200, 40));
    }
    if enabled {
        e.on_press(action)
    } else {
        e.opacity(0.45)
    }
}
fn theme_name(t: Theme) -> &'static str {
    match t {
        Theme::Classic => "Classic",
        Theme::Pastel => "Light pastel",
        Theme::PastelDark => "Dark pastel",
        Theme::NeonRetro => "Neon Retro",
        Theme::Cyberpunk => "Cyberpunk 2077",
    }
}
pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    // A portal is a separate process. Older Wayland backends may attach it
    // without enforcing modality, so never leave actionable controls behind it.
    if s.file_dialog_pending {
        return col()
            .w_full()
            .h_full()
            .padding(32.)
            .gap(12.)
            .fill(s.color(26))
            .role("dialog")
            .label("File selection in progress")
            .child(label(s, "File selection in progress"))
            .child(muted(
                s,
                "Finish or cancel in the file chooser to return to your lights.",
            ));
    }
    let mut overlays = Vec::new();
    let kit = s.kit();
    let compact = cx.window_size().0 < 1020.;
    let mut rooms = std::collections::BTreeMap::new();
    for l in &s.lights {
        rooms.insert(
            RoomKey::for_light(l, &s.library),
            s.library.metadata(l).room,
        );
    }
    let mut sidebar = col()
        .w(if compact { 190. } else { 225. })
        .h_full()
        .padding(18.)
        .gap(12.)
        .fill(s.color(4))
        .child(
            row()
                .gap(8.)
                .center_y()
                .child(rune::el().size(36., 36.).pixels(&s.icon))
                .child(
                    text("UuEyeOmega")
                        .font(if s.theme == Theme::Cyberpunk {
                            type_::TITLE.mono()
                        } else {
                            type_::TITLE
                        })
                        .color(s.color(2)),
                ),
        )
        .child(muted(s, "YOUR SPACE, YOUR LIGHT"))
        .child(button(
            s,
            "all-lights",
            format!("All lights   {}", s.lights.len()),
            true,
            |s, _| {
                s.room = RoomKey::All;
                s.settings = false;
            },
        ));
    let mut label_counts = std::collections::BTreeMap::new();
    for label in rooms.values() {
        *label_counts.entry(label.clone()).or_insert(0) += 1;
    }
    for (room, room_label) in rooms {
        let count = s
            .lights
            .iter()
            .filter(|l| RoomKey::for_light(l, &s.library) == room)
            .count();
        let selected = room == s.room;
        let display = if label_counts[&room_label] > 1 {
            match &room {
                RoomKey::Id(id) => format!("{room_label} (room {id})"),
                _ => format!("{room_label} (custom)"),
            }
        } else {
            room_label
        };
        let title = format!("{display}   {count}");
        let mut item = button(s, room.key(), title, true, move |s, _| {
            s.room = room.clone();
            s.settings = false;
            s.activity.invalidate();
            if s.current().is_some_and(|l| !s.room_matches(l)) {
                s.selected = None
            }
        });
        if selected {
            item = item.fill(s.color(13));
        }
        sidebar = sidebar.child(item);
    }
    sidebar = sidebar.child(col().grow(1.));
    sidebar = sidebar.child(muted(s, "THEME")).child(
        Select::options(
            "theme-picker",
            Theme::ALL
                .into_iter()
                .map(|theme| SelectOption::new(theme.id(), theme_name(theme))),
        )
        .label("Theme")
        .appearance(SelectAppearance::Field)
        .width(if compact { 154. } else { 189. })
        .menu_width(220.)
        .current(Some(s.theme.id()))
        .open_state(&s.theme_picker, |s: &mut State| &mut s.theme_picker)
        .on_choose(|s: &mut State, id, _| {
            if let Some(theme) = Theme::ALL.into_iter().find(|t| t.id() == id) {
                s.set_theme(theme);
            }
        })
        .build(&kit, &mut overlays),
    );
    sidebar = sidebar.child(rune::el().h(12.)).child(button(
        s,
        "settings",
        "Library & connection",
        true,
        |s, _| {
            s.settings = !s.settings;
            s.activity.invalidate();
        },
    ));
    let mut main = col().grow(1.).h_full().padding(26.).gap(16.).child(
        row()
            .w_full()
            .gap(20.)
            .child(
                col()
                    .grow(1.)
                    .gap(6.)
                    .child(
                        text(if s.settings {
                            "Library & connection".to_owned()
                        } else {
                            s.room_label()
                        })
                        .font(if s.theme == Theme::Cyberpunk {
                            type_::TITLE.mono()
                        } else {
                            type_::TITLE
                        })
                        .color(s.color(2)),
                    )
                    .child(muted(
                        s,
                        if s.settings {
                            "Names, rooms and connection"
                        } else if !s.activity.network_allowed() {
                            "Updates paused"
                        } else if s.detail_focused || s.activity.editing {
                            "Editing · updates paused"
                        } else {
                            "Updates every 10 s"
                        },
                    )),
            )
            .child(
                button(
                    s,
                    "discover",
                    if s.operation == Some(Operation::Discover) {
                        "Discovering…"
                    } else {
                        "Discover lights"
                    },
                    s.operation.is_none() && s.activity.network_allowed(),
                    |s, _| s.discover(),
                )
                .fill(s.color(20)),
            ),
    );
    if !s.message.is_empty() {
        main = main.child(muted(s, &s.message));
    }
    if !s.error.is_empty() {
        main = main.child(
            text(&s.error)
                .font(type_::LABEL)
                .color(s.color(41))
                .padding(12.)
                .fill(s.color(40)),
        );
    }
    if s.theme == Theme::NeonRetro {
        main = main.pixels_tile(&s.grid, [32., 32.]);
    }
    main = main.child(if s.settings {
        settings(s)
    } else {
        lights(s, compact)
    });
    let frame = col()
        .w_full()
        .h_full()
        .fill(s.color(1))
        .child(
            row()
                .key("window-titlebar")
                .w_full()
                .h(36.)
                .pl(cx.chrome_insets().leading.max(90.))
                .pr(cx.chrome_insets().trailing.max(14.))
                .center_y()
                .window_drag()
                .child(muted(s, "UuEyeOmega")),
        )
        .child(
            row()
                .grow(1.)
                .min_h(0.)
                .child(sidebar.scroll(rune::ScrollSpec::default()))
                .child(main.min_h(0.).scroll(rune::ScrollSpec::default())),
        );
    rune_kit::root(frame, overlays)
}
fn settings(s: &State) -> El {
    let k = s.kit();
    col()
        .gap(18.)
        .padding(22.)
        .radius(s.radius())
        .fill(s.color(26))
        .border(s.theme.border_width() as f32, s.color(27))
        .child(label(s, "Connection"))
        .child(muted(
            s,
            "Broadcast + automatic private IPv4 subnet probes (/22 or narrower).",
        ))
        .child(muted(
            s,
            "Optional subnet override; scans run only when you choose Discover.",
        ))
        .child(
            TextInput::new(&s.network)
                .label("Subnet override")
                .placeholder("192.168.0.0/24")
                .on_edit(|s: &mut State| &mut s.network)
                .build(&k)
                .key("network"),
        )
        .child(label(s, "Take your rooms with you"))
        .child(muted(
            s,
            "Version-1 JSON merges names and rooms by MAC. Imported labels win.",
        ))
        .child(muted(
            s,
            "Transfer the file using a USB drive or local share. No light settings change.",
        ))
        .child(
            row()
                .gap(12.)
                .child(button(
                    s,
                    "export",
                    "Export metadata",
                    s.operation.is_none(),
                    |s, tx| {
                        s.file_dialog_pending(true);
                        s.trace("export-dialog-opened");
                        let mut opts = FileDialogOptions::new().filter("JSON", &["json"]);
                        opts.title = "Export UuEyeOmega metadata".into();
                        opts.file_name = Some("UuEyeOmega-library.json".into());
                        tx.save_file(opts, |s: &mut State, result, _| {
                            s.file_dialog_pending(false);
                            match result {
                                Ok(Some(path)) => {
                                    s.trace("export-dialog-selected");
                                    s.export(path);
                                }
                                Err(e) => {
                                    s.trace("export-dialog-failed");
                                    s.error = e.to_string();
                                }
                                _ => s.trace("export-dialog-cancelled"),
                            }
                        })
                    },
                ))
                .child(button(
                    s,
                    "import",
                    "Import metadata",
                    s.operation.is_none(),
                    |s, tx| {
                        s.file_dialog_pending(true);
                        s.trace("import-dialog-opened");
                        let mut opts = FileDialogOptions::new().filter("JSON", &["json"]);
                        opts.title = "Import UuEyeOmega metadata".into();
                        tx.open_file(opts, |s: &mut State, result, _| {
                            s.file_dialog_pending(false);
                            match result {
                                Ok(Some(path)) => {
                                    s.trace("import-dialog-selected");
                                    s.import(path);
                                }
                                Err(e) => {
                                    s.trace("import-dialog-failed");
                                    s.error = e.to_string();
                                }
                                _ => s.trace("import-dialog-cancelled"),
                            }
                        })
                    },
                )),
        )
}
fn lights(s: &State, compact: bool) -> El {
    if s.lights.is_empty() {
        return col().w_full().child(muted(
            s,
            "Connect to the same network as your WiZ lights, then click Discover lights.",
        ));
    }
    let mut list = col().w(310.).gap(10.);
    for l in &s.lights {
        let m = s.library.metadata(l);
        if !s.room_matches(l) {
            continue;
        }
        let Ok(id) = l.id() else { continue };
        let selected = s.selected.as_ref() == Some(&id);
        let status = if !l.online {
            "Unreachable".into()
        } else if l.pilot.state == Some(true) {
            format!("On · {}%", l.pilot.dimming.unwrap_or(100))
        } else {
            "Off".into()
        };
        list = list.child(
            col()
                .key(format!("light-{id}"))
                .role("button")
                .label(m.name.clone())
                .focusable(true)
                .padding(16.)
                .gap(8.)
                .radius(s.radius())
                .fill(s.color(if selected { 50 } else { 48 }))
                .border(
                    s.theme.border_width() as f32,
                    s.color(if selected { 51 } else { 49 }),
                )
                .on_press(move |s: &mut State| s.choose(id.clone()))
                .child(label(s, m.name))
                .child(muted(s, format!("{} · {}", m.room, l.ip)))
                .child(text(status).font(type_::LABEL).color(s.color(53))),
        );
    }
    let detail = if let Some(l) = s.current() {
        let m = s.library.metadata(l);
        let k = s.kit();
        let (switch_kit, switch_on) = s.switch_style();
        let enabled = !s.busy() && l.online && s.activity.network_allowed();
        let mut panel = col()
            .key("detail-panel")
            .on_focus_within_change(|s: &mut State, focused, _| {
                s.detail_focused = focused;
                s.activity.invalidate();
            })
            .grow(1.)
            .gap(13.)
            .padding(22.)
            .radius(s.radius())
            .fill(s.color(26))
            .border(s.theme.border_width() as f32, s.color(27))
            .child(
                row().gap(16.).child(
                    col()
                        .grow(1.)
                        .gap(8.)
                        .child(
                            text(m.name)
                                .font(if s.theme == Theme::Cyberpunk {
                                    type_::TITLE.mono()
                                } else {
                                    type_::TITLE
                                })
                                .color(s.color(2)),
                        )
                        .child(muted(s, format!("{} · {}", l.ip, l.pilot.mac))),
                ),
            )
            .child(
                row()
                    .center_y()
                    .gap(12.)
                    .child(label(s, "Power"))
                    .child(
                        Switch::new(l.pilot.state == Some(true))
                            .key("detail-power")
                            .label("Power")
                            .hide_label()
                            .disabled(!enabled)
                            .flat()
                            .track_on_color(switch_on)
                            .on_toggle(|s: &mut State| {
                                let state = s.current().and_then(|l| l.pilot.state) != Some(true);
                                s.write(Command {
                                    power: Some(state),
                                    ..Default::default()
                                });
                            })
                            .build(&switch_kit),
                    )
                    .child(muted(
                        s,
                        if l.pilot.state == Some(true) {
                            "On"
                        } else {
                            "Off"
                        },
                    )),
            );
        for (i, title, min, max, step) in [
            (0, "Brightness (%)", 10., 100., 1.),
            (
                1,
                "White tone (K)",
                l.capabilities.kelvin_min as f32,
                l.capabilities.kelvin_max as f32,
                100.,
            ),
        ] {
            if i == 1 && !l.capabilities.temperature {
                continue;
            }
            panel = panel.child(
                Slider::new(format!("detail-slider-{i}"), s.values[i])
                    .range(min..=max)
                    .step(step)
                    .width(300.)
                    .label(format!("{title}   {}", s.values[i] as u16))
                    .disabled(!enabled)
                    .on_change(move |s: &mut State, v, done| s.slider(i, v, done))
                    .build(&k),
            );
        }
        if l.capabilities.temperature {
            let kelvins = [
                l.capabilities.kelvin_min,
                4200u16.clamp(l.capabilities.kelvin_min, l.capabilities.kelvin_max),
                l.capabilities.kelvin_max,
            ];
            let selected = l
                .pilot
                .temp
                .and_then(|_| kelvins.iter().position(|&k| k == s.values[1] as u16));
            panel = panel.child(
                row().child(
                    SegmentedControl::new(&["Warm", "Neutral", "Cool"], selected)
                        .key("white-tone-presets")
                        .segment_key(0, "white-Warm")
                        .segment_key(1, "white-Neutral")
                        .segment_key(2, "white-Cool")
                        .label("White tone presets")
                        .aria_disabled(!enabled)
                        .on_pick(move |s: &mut State, index: usize, _| {
                            if !enabled {
                                return;
                            }
                            if let Some(&kelvin) = kelvins.get(index) {
                                s.write(Command {
                                    color: Some(uueyeomega_core::model::ColorMode::Temperature(
                                        kelvin,
                                    )),
                                    ..Default::default()
                                });
                            }
                        })
                        .build(&k),
                ),
            );
        }
        if l.capabilities.rgb {
            panel = panel.child(label(s, "Color")).child(
                ColorPicker::new(Hsv::from_srgb8([
                    s.values[2] as u8,
                    s.values[3] as u8,
                    s.values[4] as u8,
                ]))
                .label("Light color")
                .inputs(&s.color_inputs, |s: &mut State| {
                    s.activity.invalidate();
                    &mut s.color_inputs
                })
                .size(300., 130.)
                .disabled(!enabled)
                .on_change(|s: &mut State, hsv, _| {
                    s.activity.invalidate();
                    s.activity.editing = true;
                    let rgb = hsv.to_srgb8();
                    for (i, v) in rgb.into_iter().enumerate() {
                        s.values[i + 2] = v as f32;
                    }
                })
                .on_commit(|s: &mut State, hsv, _| {
                    let rgb = hsv.to_srgb8();
                    s.activity.editing = false;
                    s.write(Command {
                        color: Some(uueyeomega_core::model::ColorMode::Rgb(rgb)),
                        ..Default::default()
                    });
                })
                .on_cancel(|s: &mut State, _, _| {
                    s.activity.editing = false;
                    s.sync_controls();
                })
                .build(&k)
                .key("detail-color"),
            );
        }
        let mut effects = col().gap(13.).pt(8.);
        if s.effects_open {
            effects = effects
                .child(
                    Slider::new("detail-slider-6", s.values[6])
                        .range(10.0..=200.0)
                        .width(300.)
                        .label("Effect speed")
                        .disabled(!enabled)
                        .on_change(|s: &mut State, v, done| s.slider(6, v, done))
                        .build(&k),
                )
                .child(label(s, "Scene ID"))
                .child(
                    row()
                        .gap(10.)
                        .child(
                            NumberField::new(&s.scene)
                                .label("Scene ID")
                                .range(1.0..=1000.0)
                                .integer()
                                .on_edit(|s: &mut State| {
                                    s.activity.invalidate();
                                    s.scene_dirty = true;
                                    &mut s.scene
                                })
                                .build(&k)
                                .key("detail-scene"),
                        )
                        .child(button(
                            s,
                            "detail-apply-scene",
                            "Apply scene",
                            enabled,
                            |s, _| {
                                if let Some(v) = s.scene.value() {
                                    s.scene_dirty = false;
                                    s.write(Command {
                                        color: Some(uueyeomega_core::model::ColorMode::Scene(
                                            v as u16,
                                        )),
                                        ..Default::default()
                                    });
                                }
                            },
                        )),
                );
        }
        panel = panel.child(
            Collapsible::new("Advanced effects", s.effects_open)
                .key("effects-toggle")
                .arrow_always()
                .on_toggle(|s: &mut State| s.effects_open = !s.effects_open)
                .child(effects)
                .build(&k),
        );
        panel
            .child(muted(
                s,
                "Adjustments keep the light on or off. Effect support varies by model.",
            ))
            .child(label(s, "Make it yours"))
            .child(
                TextInput::new(&s.name)
                    .label("Light name")
                    .placeholder("Light name")
                    .on_edit(|s: &mut State| {
                        s.activity.invalidate();
                        &mut s.name
                    })
                    .build(&k)
                    .key("detail-name"),
            )
            .child(
                TextInput::new(&s.room_name)
                    .label("Room name")
                    .placeholder("Room name")
                    .on_edit(|s: &mut State| {
                        s.activity.invalidate();
                        &mut s.room_name
                    })
                    .build(&k)
                    .key("detail-room"),
            )
            .child(muted(s, "Room names apply to every light in that room."))
            .child(row().child(button(
                s,
                "detail-save",
                "Save details",
                s.operation.is_none(),
                |s, _| s.save_metadata(),
            )))
    } else {
        col()
            .grow(1.)
            .padding(22.)
            .child(muted(s, "Select a light to adjust it or edit its details."))
    };
    if compact {
        col()
            .w_full()
            .gap(18.)
            .child(list.w_full())
            .child(detail.w_full().grow(0.))
    } else {
        row().gap(22.).child(list).child(detail)
    }
}
