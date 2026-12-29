#![forbid(unsafe_code)]
#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]
mod native_test;
mod state;
mod view;
use rune::{App, AppSpec, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec};
use state::State;
fn main() {
    if let Err(e) = rune::set_app_icon(include_bytes!("../../../assets/icons/appicon.png").to_vec())
    {
        eprintln!("App icon: {e}")
    }
    let mut app = App::new(AppSpec {
        min_size: Some((850., 620.)),
        on_key: Some(|s: &mut State, ev, tx| {
            if s.file_dialog_pending {
                return true;
            }
            match ev.key {
                rune::Key::Command('w') => {
                    s.trace("close-shortcut");
                    tx.close_window()
                }
                rune::Key::Command('q') => {
                    s.trace("quit-shortcut");
                    tx.quit()
                }
                _ => return false,
            }
            true
        }),
        setup: Some(|s: &mut State, w| s.wake = Some(w)),
        poll: Some(state::poll),
        scenes: &[
            ("demo", demo),
            ("classic", |s| {
                demo(s);
                s.theme = uueyeomega_core::Theme::Classic;
            }),
            ("light", |s| {
                demo(s);
                s.theme = uueyeomega_core::Theme::Pastel;
            }),
            ("retro", |s| {
                demo(s);
                s.theme = uueyeomega_core::Theme::NeonRetro;
            }),
            ("cyberpunk", |s| {
                demo(s);
                s.theme = uueyeomega_core::Theme::Cyberpunk;
            }),
            ("settings", |s| {
                demo(s);
                s.settings = true;
            }),
        ],
        ..AppSpec::new(
            if std::env::var_os("UUEYEOMEGA_NATIVE_TEST_DIR").is_some() {
                "UuEyeOmega Native Tests"
            } else {
                "UuEyeOmega"
            },
            (1180., 790.),
            init,
            view::view,
        )
    })
    .titlebar(rune::Titlebar::new(36.))
    .app_id("local.uueyeomega.rust")
    .on_focus(|s, focused, _| s.foreground(focused))
    .on_visibility(|s, visible, _| s.visibility(visible))
    .on_close(|s, tx| {
        s.closed_to_tray = s.tray_available;
        s.foreground(false);
        s.visibility(false);
        s.trace("closed");
        if !s.tray_available {
            tx.quit();
        }
    })
    .on_quit(|s, _| {
        s.foreground(false);
        s.trace("quit")
    });
    let handle = app.handle();
    app = app.on_ready(move |_| {
        handle.update(|s, tx| {
            s.visibility(tx.window_visible());
            s.load();
        })
    });
    let headless = std::env::args().any(|a| {
        matches!(
            a.as_str(),
            "--snap" | "--tree" | "--script" | "--list-scenes"
        )
    });
    let tray = if !headless {
        let handle = app.handle();
        match TrayIcon::from_png(include_bytes!("../../../assets/icons/tray.png")).and_then(
            |icon| {
                Tray::new(
                    TraySpec::new("local.uueyeomega.rust", "UuEyeOmega", icon)
                        .tooltip("UuEyeOmega")
                        .menu(vec![
                            TrayItem::action("open", "Open UuEyeOmega"),
                            TrayItem::Separator,
                            TrayItem::action("quit", "Quit"),
                        ]),
                    move |event| match event {
                        TrayEvent::Activate { token } => {
                            handle.update(|s, _| s.trace("tray-activate"));
                            if let Some(token) = token {
                                handle.activate(token)
                            } else {
                                handle.open()
                            }
                        }
                        TrayEvent::Menu(id) if id == "open" => {
                            handle.update(|s, _| s.trace("tray-open"));
                            // Wayland menu activation tokens must be consumed in this callback.
                            if let Some(token) = Tray::take_activation_token() {
                                handle.activate(token)
                            } else {
                                handle.open()
                            }
                        }
                        TrayEvent::HostChanged(shown) => {
                            let restore = handle.clone();
                            handle.update(move |s, _| {
                                if s.tray_host_changed(shown) {
                                    restore.open();
                                }
                            });
                        }
                        TrayEvent::Menu(id) if id == "quit" => {
                            handle.update(|s, _| s.trace("tray-quit"));
                            handle.quit()
                        }
                        _ => {}
                    },
                )
            },
        ) {
            Ok(tray) => Some(tray),
            Err(e) => {
                eprintln!("Tray unavailable: {e}");
                app.handle().update(move |s, _| {
                    s.error = format!("Tray unavailable; closing this window will quit: {e}")
                });
                None
            }
        }
    } else {
        None
    };
    if let Some(tray) = &tray {
        if let Some(shown) = tray.host_shown() {
            app.handle().update(move |s, _| {
                s.tray_host_changed(shown);
            });
        }
        app = app.keep_running();
    }
    app.run();
    drop(tray);
}
fn init() -> State {
    let mut s = State::default();
    native_test::configure(&mut s);
    s
}
fn demo(s: &mut State) {
    s.preview = true;
    s.visibility(true);
    s.foreground(true);
    use uueyeomega_core::model::{Light, Pilot};
    for (i, room) in [1, 2, 3, 2].into_iter().enumerate() {
        s.lights.push(Light {
            ip: std::net::Ipv4Addr::new(192, 168, 0, 45 + i as u8),
            pilot: Pilot {
                mac: format!("00:00:00:00:00:{i:02x}"),
                state: Some(i != 2),
                dimming: Some(73),
                temp: Some(3440),
                ..Default::default()
            },
            room_id: Some(room),
            capabilities: uueyeomega_core::capabilities::Capabilities::detect(
                if i == 1 {
                    "ESP24_SHRGBC_01"
                } else {
                    "ESP21_SHTW_01"
                },
                &serde_json::json!({"cctRange":[2700,6500]}),
                &Pilot::default(),
            ),
            online: true,
        });
    }
    s.selected = s.lights[0].id().ok();
    s.sync_draft();
    s.message = "Preview · simulated lights (no network)".into();
}

#[cfg(test)]
mod ui_tests {
    use super::*;
    use rune::{Env, Runtime};
    #[test]
    fn power_switch_and_theme_combobox_work_without_manual_refresh() {
        let mut state = State::default();
        demo(&mut state);
        let mut rt = Runtime::new(
            state,
            view::view,
            (1180., 1000.),
            Env {
                system_dark: true,
                scale: 1.,
            },
        );
        rt.frame(0.);
        assert!(rt.find("refresh").is_none());
        let (x, y) = rt.find("detail-power").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        assert_eq!(rt.state.lights[0].pilot.state, Some(false));
        let (x, y) = rt.find("theme-picker-trigger").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..4 {
            rt.frame(0.016);
        }
        let (x, y) = rt
            .find("theme-picker-option-neon-retro")
            .expect("Neon Retro option");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        assert_eq!(rt.state.theme, uueyeomega_core::Theme::NeonRetro);
        assert!(rt.find("settings").is_some());
        assert!(rt.find("theme-picker-option-settings").is_none());
        let (x, y) = rt.find("effects-toggle-trigger").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        let (save, _) = rt.presented("detail-save").unwrap();
        let (apply, _) = rt.presented("detail-apply-scene").unwrap();
        assert!(
            (save[2] - apply[2]).abs() < 25.,
            "save {save:?}, apply {apply:?}"
        );
    }
    #[test]
    fn white_and_rgb_lights_expose_different_controls() {
        let mut state = State::default();
        demo(&mut state);
        let mut rt = Runtime::new(
            state,
            view::view,
            (1180., 1000.),
            Env {
                system_dark: true,
                scale: 1.,
            },
        );
        rt.frame(0.);
        assert!(rt.find("detail-color").is_none());
        assert!(rt.find("white-Warm").is_some());
        let id = rt.state.lights[1].id().unwrap();
        rt.update(move |s, _| s.choose(id));
        rt.frame(0.016);
        assert!(rt.find("detail-color").is_some());
    }
    #[test]
    fn switch_contrast_is_clear_in_every_theme() {
        fn luminance(c: rune::Color) -> f32 {
            0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
        }
        fn contrast(a: rune::Color, b: rune::Color) -> f32 {
            let (a, b) = (luminance(a), luminance(b));
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        }
        let mut s = State::default();
        for theme in uueyeomega_core::Theme::ALL {
            s.theme = theme;
            let (k, on) = s.switch_style();
            assert!(contrast(k.c.knob_on, on) >= 3., "on thumb {:?}", theme);
            assert!(
                contrast(k.c.knob, k.c.layer_04) >= 3.,
                "off thumb {:?}",
                theme
            );
            assert!(contrast(on, s.color(26)) >= 3., "on track {:?}", theme);
            assert!(
                contrast(k.c.layer_04, s.color(26)) >= 3.,
                "off track {:?}",
                theme
            );
        }
    }
    #[test]
    fn tone_segments_apply_presets_and_disclosure_expands_and_collapses() {
        let mut state = State::default();
        demo(&mut state);
        let mut rt = Runtime::new(
            state,
            view::view,
            (1180., 1100.),
            Env {
                system_dark: true,
                scale: 1.,
            },
        );
        rt.frame(0.);
        assert!(rt.find("detail-scene").is_none());
        let (x, y) = rt.find("white-Warm").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        assert_eq!(rt.state.lights[0].pilot.temp, Some(2700));
        let (x, y) = rt.find("effects-toggle-trigger").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..20 {
            rt.frame(0.016);
        }
        assert!(rt.state.effects_open);
        assert!(rt.find("detail-scene").is_some());
        let (x, y) = rt.find("effects-toggle-trigger").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..20 {
            rt.frame(0.016);
        }
        assert!(!rt.state.effects_open);
        assert!(rt.find("detail-scene").is_none());
    }
    #[test]
    fn compact_layout_keeps_controls_inside_window_width() {
        let mut state = State::default();
        demo(&mut state);
        let mut rt = Runtime::new(
            state,
            view::view,
            (850., 620.),
            Env {
                system_dark: true,
                scale: 1.,
            },
        );
        rt.frame(0.);
        let (rect, _) = rt.presented("detail-slider-0").expect("brightness slider");
        assert!(
            rect[0] >= 0. && rect[0] + rect[2] <= 850.,
            "slider rect: {rect:?}"
        );
        assert!(rt.find("window-titlebar").is_some());
    }
    #[test]
    fn file_chooser_unmounts_background_actions_and_restores_view() {
        let mut state = State::default();
        demo(&mut state);
        state.settings = true;
        let mut rt = Runtime::new(
            state,
            view::view,
            (1180., 1000.),
            Env {
                system_dark: true,
                scale: 1.,
            },
        );
        rt.frame(0.);
        assert!(rt.find("import").is_some());
        rt.update(|s, _| s.file_dialog_pending(true));
        rt.frame(0.016);
        assert!(rt.find("import").is_none());
        assert!(rt.find("export").is_none());
        assert!(rt.find("all-lights").is_none());
        rt.update(|s, _| s.file_dialog_pending(false));
        rt.frame(0.032);
        assert!(rt.find("import").is_some());
        assert!(rt.state.settings);
    }
    #[test]
    fn room_sidebar_and_filter_use_ids_when_labels_match_or_change() {
        let mut state = State::default();
        demo(&mut state);
        state.library.rooms.insert("1".into(), "Office".into());
        state.library.rooms.insert("2".into(), "Office".into());
        let first = state.lights[0].id().unwrap();
        let second = state.lights[1].id().unwrap();
        let mut rt = Runtime::new(
            state,
            view::view,
            (1180., 1000.),
            Env {
                system_dark: true,
                scale: 1.,
            },
        );
        rt.frame(0.);
        assert!(rt.find("room-id-1").is_some());
        let (x, y) = rt.find("room-id-2").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        assert_eq!(rt.state.room, state::RoomKey::Id(2));
        assert!(rt.find(&format!("light-{first}")).is_none());
        assert!(rt.find(&format!("light-{second}")).is_some());
        rt.update(|s, _| {
            s.library.rooms.insert("2".into(), "Studio".into());
        });
        rt.frame(0.032);
        assert_eq!(rt.state.room, state::RoomKey::Id(2));
        assert_eq!(rt.state.room_label(), "Studio");
        assert!(rt.find("room-id-2").is_some());
        assert!(rt.find(&format!("light-{first}")).is_none());
        assert!(rt.find(&format!("light-{second}")).is_some());
    }
    #[test]
    fn list_detail_selection_is_native_and_stable() {
        let mut state = State::default();
        demo(&mut state);
        let mut rt = Runtime::new(
            state,
            view::view,
            (1180., 1000.),
            Env {
                system_dark: true,
                scale: 1.,
            },
        );
        rt.frame(0.);
        let id = rt.state.lights[1].id().unwrap();
        let (x, y) = rt.find(&format!("light-{id}")).unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        assert_eq!(rt.state.selected.as_ref(), Some(&id));
        assert!(rt.find("detail-slider-0").is_some());
    }
}
