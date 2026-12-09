//! 10-Band Analog Graphic Equalizer and ReplayGain popover UI.

use crate::audio::AudioEngine;
use crate::dsp::{
    DspConfig, EqPreset, ReplayGainMode, EQ_BAND_COUNT, EQ_BAND_LABELS, EQ_BAND_TOOLTIPS_HZ,
    EQ_UI_MAX_DB, EQ_UI_MIN_DB,
};
use crate::i18n::{self, Language};
use crate::state::StateManager;
use crate::theme::Theme;
use gtk::glib;
use gtk::prelude::*;
use gtk::{DrawingArea, Orientation};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

fn format_db(val: f64) -> String {
    let rounded = (val * 10.0).round() / 10.0;
    if rounded.abs() < 0.05 {
        "0.0".to_string()
    } else {
        format!("{rounded:+.1}")
    }
}

/// Builds the compact `EQ` MenuButton + 10-band Graphic EQ / ReplayGain popover for the transport bar.
pub fn build_eq_bar_button(audio: &Arc<AudioEngine>, state_mgr: &StateManager) -> gtk::MenuButton {
    let menu_btn = gtk::MenuButton::new();
    menu_btn.add_css_class("control-button");
    menu_btn.add_css_class("eq-button");

    let btn_inner = gtk::Box::new(Orientation::Horizontal, 5);
    let glyph = DrawingArea::new();
    glyph.set_content_width(14);
    glyph.set_content_height(14);
    glyph.set_valign(gtk::Align::Center);
    {
        let state_draw = state_mgr.clone();
        let btn_weak = menu_btn.downgrade();
        glyph.set_draw_func(move |_, cr, w, h| {
            let active = btn_weak
                .upgrade()
                .is_some_and(|b| b.has_css_class("active"));
            let theme = Theme::from_id(state_draw.snapshot().theme());
            let (ar, ag, ab) = theme.accent_rgb();
            if active {
                cr.set_source_rgba(ar, ag, ab, 0.96);
            } else {
                cr.set_source_rgba(0.68, 0.70, 0.74, 0.92);
            }
            let w = w as f64;
            let h = h as f64;
            cr.set_line_width(1.5);
            cr.set_line_cap(gtk::cairo::LineCap::Round);
            let cols = [0.22 * w, 0.50 * w, 0.78 * w];
            let knobs = [0.68 * h, 0.28 * h, 0.52 * h];
            for (x, ky) in cols.iter().zip(knobs.iter()) {
                cr.move_to(*x, 2.0);
                cr.line_to(*x, h - 2.0);
                let _ = cr.stroke();
                cr.arc(*x, *ky, 2.0, 0.0, std::f64::consts::TAU);
                let _ = cr.fill();
            }
        });
    }

    let badge_lbl = gtk::Label::new(Some("EQ"));
    badge_lbl.add_css_class("dj-bar-label");
    btn_inner.append(&glyph);
    btn_inner.append(&badge_lbl);
    menu_btn.set_child(Some(&btn_inner));

    let pop = gtk::Popover::new();
    pop.add_css_class("dj-popover");
    pop.add_css_class("eq-popover");

    let root = gtk::Box::new(Orientation::Vertical, 10);
    root.set_margin_start(10);
    root.set_margin_end(10);
    root.set_margin_top(10);
    root.set_margin_bottom(10);
    root.set_width_request(470);

    // 1. Header: Title + Live RG Badge + Reset Flat + EQ Enable Switch
    let header = gtk::Box::new(Orientation::Horizontal, 8);
    let title_lbl = gtk::Label::new(None);
    title_lbl.add_css_class("sidebar-section-title");
    title_lbl.set_xalign(0.0);
    i18n::bind_label(&title_lbl, |l| {
        i18n::pick_for(l, "10-BAND EQ & REPLAYGAIN", "EQUALIZADOR & REPLAYGAIN")
    });

    let rg_status_pill = gtk::Label::new(None);
    rg_status_pill.add_css_class("dj-status-pill");
    rg_status_pill.set_hexpand(true);
    rg_status_pill.set_halign(gtk::Align::Start);

    let reset_btn = gtk::Button::new();
    reset_btn.add_css_class("queue-clear");
    i18n::bind_button_label(&reset_btn, |l| i18n::pick_for(l, "Reset", "Zerar"));

    let eq_switch = gtk::Switch::new();
    eq_switch.set_valign(gtk::Align::Center);
    i18n::bind_tooltip(&eq_switch, |l| {
        i18n::pick_for(
            l,
            "Toggle 10-band equalizer processing on/off",
            "Liga ou desliga os filtros do equalizador de 10 bandas",
        )
    });

    header.append(&title_lbl);
    header.append(&rg_status_pill);
    header.append(&reset_btn);
    header.append(&eq_switch);
    root.append(&header);

    // 2. Presets Bar
    let preset_row = gtk::Box::new(Orientation::Horizontal, 4);
    preset_row.add_css_class("dj-pill-group");
    preset_row.set_halign(gtk::Align::Fill);
    preset_row.set_homogeneous(true);
    let mut preset_btns = Vec::new();
    for &preset in EqPreset::BUILTINS.iter() {
        let btn = gtk::ToggleButton::new();
        btn.add_css_class("dj-pill-btn");
        i18n::bind_button_label(&btn, move |l| preset.label(l));
        preset_row.append(&btn);
        preset_btns.push((preset, btn));
    }
    root.append(&preset_row);

    // 3. 10-Band Vertical Graphic Equalizer Sliders + dB Readouts
    let rack_frame = gtk::Box::new(Orientation::Horizontal, 6);
    rack_frame.add_css_class("eq-rack");

    let axis_col = gtk::Box::new(Orientation::Vertical, 0);
    axis_col.set_margin_top(18);
    axis_col.set_margin_bottom(18);
    for (i, mark) in ["+12", "0 dB", "-12"].iter().enumerate() {
        let l = gtk::Label::new(Some(mark));
        l.add_css_class("eq-axis-label");
        l.set_xalign(1.0);
        if i == 1 {
            l.set_vexpand(true);
            l.set_valign(gtk::Align::Center);
        }
        axis_col.append(&l);
    }
    rack_frame.append(&axis_col);

    let bands_row = gtk::Box::new(Orientation::Horizontal, 2);
    bands_row.set_homogeneous(true);
    bands_row.set_hexpand(true);

    let mut band_scales = Vec::with_capacity(EQ_BAND_COUNT);
    let mut band_val_lbls = Vec::with_capacity(EQ_BAND_COUNT);

    for i in 0..EQ_BAND_COUNT {
        let col = gtk::Box::new(Orientation::Vertical, 3);
        col.set_halign(gtk::Align::Center);

        let val_lbl = gtk::Label::new(Some("0.0"));
        val_lbl.add_css_class("eq-val-label");

        let scale = gtk::Scale::with_range(Orientation::Vertical, EQ_UI_MIN_DB, EQ_UI_MAX_DB, 0.5);
        scale.set_inverted(true);
        scale.set_draw_value(false);
        scale.set_size_request(28, 114);
        scale.add_css_class("eq-band-slider");
        scale.set_tooltip_text(Some(&format!("{} Hz", EQ_BAND_TOOLTIPS_HZ[i])));

        let freq_lbl = gtk::Label::new(Some(EQ_BAND_LABELS[i]));
        freq_lbl.add_css_class("eq-freq-label");

        col.append(&val_lbl);
        col.append(&scale);
        col.append(&freq_lbl);
        bands_row.append(&col);

        band_scales.push(scale);
        band_val_lbls.push(val_lbl);
    }
    rack_frame.append(&bands_row);
    root.append(&rack_frame);

    // 4. EQ Preamp + ReplayGain Controls + Anti-Clip Limiter
    let tuning_box = gtk::Box::new(Orientation::Vertical, 8);
    tuning_box.add_css_class("eq-tuning-box");

    // Helper row builder for horizontal dB sliders
    let make_slider_row =
        |title_en: &'static str, title_pt: &'static str, min_db: f64, max_db: f64| {
            let row = gtk::Box::new(Orientation::Horizontal, 8);
            let lbl = gtk::Label::new(None);
            i18n::bind_label(&lbl, move |l| i18n::pick_for(l, title_en, title_pt));
            lbl.add_css_class("eq-param-label");
            lbl.set_width_chars(15);
            lbl.set_xalign(0.0);

            let scale = gtk::Scale::with_range(Orientation::Horizontal, min_db, max_db, 0.5);
            scale.set_hexpand(true);
            scale.set_draw_value(false);
            scale.add_css_class("timeline-scale");

            let readout = gtk::Label::new(Some("0.0 dB"));
            readout.add_css_class("eq-val-label");
            readout.set_width_chars(7);
            readout.set_xalign(1.0);

            row.append(&lbl);
            row.append(&scale);
            row.append(&readout);
            (row, scale, readout)
        };

    let (eq_pre_row, eq_pre_scale, eq_pre_readout) =
        make_slider_row("EQ Preamp", "Pré-Amp EQ", -12.0, 12.0);
    tuning_box.append(&eq_pre_row);

    let rg_mode_row = gtk::Box::new(Orientation::Horizontal, 8);
    let rg_lbl = gtk::Label::new(None);
    i18n::bind_label(&rg_lbl, |l| i18n::pick_for(l, "ReplayGain", "ReplayGain"));
    rg_lbl.add_css_class("eq-param-label");
    rg_lbl.set_hexpand(true);
    rg_lbl.set_xalign(0.0);

    let rg_pills = gtk::Box::new(Orientation::Horizontal, 4);
    rg_pills.add_css_class("dj-pill-group");
    let mut rg_btns = Vec::new();
    for mode in ReplayGainMode::ALL {
        let b = gtk::ToggleButton::new();
        b.add_css_class("dj-pill-btn");
        i18n::bind_button_label(&b, move |l| mode.label(l));
        rg_pills.append(&b);
        rg_btns.push((mode, b));
    }
    rg_mode_row.append(&rg_lbl);
    rg_mode_row.append(&rg_pills);
    tuning_box.append(&rg_mode_row);

    let (rg_pre_row, rg_pre_scale, rg_pre_readout) =
        make_slider_row("RG Target Trim", "Ganho RG", -12.0, 12.0);
    let (rg_fb_row, rg_fb_scale, rg_fb_readout) =
        make_slider_row("Untagged Gain", "Sem Tag RG", -12.0, 6.0);
    tuning_box.append(&rg_pre_row);
    tuning_box.append(&rg_fb_row);

    let chk_limiter = gtk::CheckButton::new();
    {
        let weak = chk_limiter.downgrade();
        i18n::connect(&chk_limiter, move |l| {
            if let Some(b) = weak.upgrade() {
                b.set_label(Some(i18n::pick_for(
                    l,
                    "Soft Anti-Clip Limiter (protect peaks when boosting EQ)",
                    "Limitador Anti-Clipping (protege picos ao reforçar EQ)",
                )));
            }
        });
    }
    tuning_box.append(&chk_limiter);
    root.append(&tuning_box);

    pop.set_child(Some(&root));
    menu_btn.set_popover(Some(&pop));

    // Shared reactive state synchronization
    type DspSyncFn = Rc<dyn Fn(&DspConfig, Language)>;
    let current_cfg = Rc::new(RefCell::new(state_mgr.snapshot().dsp.clamped()));
    let updating = Rc::new(Cell::new(false));

    let sync_ui: DspSyncFn = {
        let mb_weak = menu_btn.downgrade();
        let glyph_weak = glyph.downgrade();
        let switch_weak = eq_switch.downgrade();
        let preset_weak: Vec<(EqPreset, glib::WeakRef<gtk::ToggleButton>)> = preset_btns
            .iter()
            .map(|(p, b)| (*p, b.downgrade()))
            .collect();
        let band_scales_w: Vec<glib::WeakRef<gtk::Scale>> =
            band_scales.iter().map(|s| s.downgrade()).collect();
        let band_lbls_w: Vec<glib::WeakRef<gtk::Label>> =
            band_val_lbls.iter().map(|l| l.downgrade()).collect();
        let eq_pre_w = eq_pre_scale.downgrade();
        let eq_pre_lbl_w = eq_pre_readout.downgrade();
        let rg_btns_w: Vec<(ReplayGainMode, glib::WeakRef<gtk::ToggleButton>)> =
            rg_btns.iter().map(|(m, b)| (*m, b.downgrade())).collect();
        let rg_pre_w = rg_pre_scale.downgrade();
        let rg_pre_lbl_w = rg_pre_readout.downgrade();
        let rg_fb_w = rg_fb_scale.downgrade();
        let rg_fb_lbl_w = rg_fb_readout.downgrade();
        let lim_w = chk_limiter.downgrade();
        let pill_w = rg_status_pill.downgrade();
        let upd = updating.clone();
        let audio_ref = audio.clone();

        Rc::new(move |cfg: &DspConfig, lang: Language| {
            upd.set(true);
            if let Some(sw) = switch_weak.upgrade() {
                sw.set_active(cfg.eq_enabled);
                sw.set_state(cfg.eq_enabled);
            }
            for (preset, w) in &preset_weak {
                if let Some(btn) = w.upgrade() {
                    btn.set_active(cfg.eq_enabled && cfg.eq_preset == *preset);
                }
            }
            for i in 0..EQ_BAND_COUNT {
                let db = cfg.eq_bands[i];
                if let Some(sc) = band_scales_w[i].upgrade() {
                    sc.set_value(db);
                    sc.set_sensitive(cfg.eq_enabled);
                }
                if let Some(lbl) = band_lbls_w[i].upgrade() {
                    lbl.set_text(&format_db(db));
                    lbl.set_opacity(if cfg.eq_enabled { 1.0 } else { 0.45 });
                }
            }
            if let Some(sc) = eq_pre_w.upgrade() {
                sc.set_value(cfg.eq_preamp_db);
                sc.set_sensitive(cfg.eq_enabled);
            }
            if let Some(lbl) = eq_pre_lbl_w.upgrade() {
                lbl.set_text(&format!("{} dB", format_db(cfg.eq_preamp_db)));
            }
            let rg_on = cfg.rg_mode != ReplayGainMode::Off;
            for (mode, w) in &rg_btns_w {
                if let Some(btn) = w.upgrade() {
                    btn.set_active(cfg.rg_mode == *mode);
                }
            }
            if let Some(sc) = rg_pre_w.upgrade() {
                sc.set_value(cfg.rg_preamp_db);
                sc.set_sensitive(rg_on);
            }
            if let Some(lbl) = rg_pre_lbl_w.upgrade() {
                lbl.set_text(&format!("{} dB", format_db(cfg.rg_preamp_db)));
            }
            if let Some(sc) = rg_fb_w.upgrade() {
                sc.set_value(cfg.rg_fallback_db);
                sc.set_sensitive(rg_on);
            }
            if let Some(lbl) = rg_fb_lbl_w.upgrade() {
                lbl.set_text(&format!("{} dB", format_db(cfg.rg_fallback_db)));
            }
            if let Some(chk) = lim_w.upgrade() {
                chk.set_active(cfg.limiter_enabled);
            }
            upd.set(false);

            let (rg_db, rg_src) = audio_ref.active_replaygain_status();
            if let Some(pill) = pill_w.upgrade() {
                let mut text = rg_src.format_status(rg_db, lang);
                if cfg.eq_preset == EqPreset::Custom && cfg.eq_enabled {
                    text = format!("{} · {text}", EqPreset::Custom.label(lang));
                }
                pill.set_text(&text);
                if rg_on || cfg.is_eq_active() {
                    pill.add_css_class("active");
                } else {
                    pill.remove_css_class("active");
                }
            }
            if let Some(mb) = mb_weak.upgrade() {
                let is_live = cfg.is_eq_active() || rg_on;
                if is_live {
                    mb.add_css_class("active");
                } else {
                    mb.remove_css_class("active");
                }
                let tip = match lang {
                    Language::En => format!(
                        "EQ: {} ({}) · {}",
                        if cfg.eq_enabled {
                            cfg.eq_preset.label(lang)
                        } else {
                            "Bypassed"
                        },
                        rg_src.format_status(rg_db, lang),
                        "Click to adjust 10-band EQ & ReplayGain"
                    ),
                    Language::PtBr => format!(
                        "EQ: {} ({}) · {}",
                        if cfg.eq_enabled {
                            cfg.eq_preset.label(lang)
                        } else {
                            "Bypass"
                        },
                        rg_src.format_status(rg_db, lang),
                        "Clique para ajustar EQ de 10 bandas e ReplayGain"
                    ),
                };
                mb.set_tooltip_text(Some(&tip));
            }
            if let Some(g) = glyph_weak.upgrade() {
                g.queue_draw();
            }
        })
    };

    let apply_cfg = {
        let cur = current_cfg.clone();
        let a = audio.clone();
        let sm = state_mgr.clone();
        let sync = sync_ui.clone();
        Rc::new(move |next: DspConfig, flush_now: bool| {
            let clean = next.clamped();
            *cur.borrow_mut() = clean.clone();
            a.set_dsp(clean.clone());
            sm.update_dsp(clean.clone());
            if flush_now {
                sm.flush_if_dirty();
            }
            sync(&clean, i18n::current());
        })
    };

    // Initial sync & audio DSP hydration
    {
        let init_cfg = current_cfg.borrow().clone();
        audio.set_dsp(init_cfg.clone());
        sync_ui(&init_cfg, i18n::current());
    }

    // Wire EQ master switch
    {
        let upd = updating.clone();
        let cur = current_cfg.clone();
        let ap = apply_cfg.clone();
        eq_switch.connect_active_notify(move |sw| {
            let active = sw.is_active();
            sw.set_state(active);
            if !upd.get() {
                let mut cfg = cur.borrow().clone();
                cfg.eq_enabled = active;
                ap(cfg, true);
            }
        });
    }

    // Wire Reset button
    {
        let cur = current_cfg.clone();
        let ap = apply_cfg.clone();
        reset_btn.connect_clicked(move |_| {
            let mut cfg = cur.borrow().clone();
            cfg.eq_enabled = true;
            cfg.apply_preset(EqPreset::Flat);
            cfg.eq_preamp_db = 0.0;
            ap(cfg, true);
        });
    }

    // Wire Preset buttons
    for (preset, btn) in preset_btns {
        let upd = updating.clone();
        let cur = current_cfg.clone();
        let ap = apply_cfg.clone();
        btn.connect_toggled(move |b| {
            if !upd.get() && b.is_active() {
                let mut cfg = cur.borrow().clone();
                cfg.eq_enabled = true;
                cfg.apply_preset(preset);
                ap(cfg, true);
            }
        });
    }

    // Wire 10 Band sliders
    for (idx, scale) in band_scales.into_iter().enumerate() {
        let upd = updating.clone();
        let cur = current_cfg.clone();
        let ap = apply_cfg.clone();
        scale.connect_value_changed(move |sc| {
            if upd.get() {
                return;
            }
            let mut cfg = cur.borrow().clone();
            cfg.eq_bands[idx] = sc.value();
            cfg.eq_preset = EqPreset::detect(&cfg.eq_bands);
            ap(cfg, false);
        });
    }

    // Wire EQ Preamp, RG Mode, RG Pre-Amp, Untagged Fallback, Limiter
    {
        let upd = updating.clone();
        let cur = current_cfg.clone();
        let ap = apply_cfg.clone();
        eq_pre_scale.connect_value_changed(move |sc| {
            if !upd.get() {
                let mut cfg = cur.borrow().clone();
                cfg.eq_preamp_db = sc.value();
                ap(cfg, false);
            }
        });
    }
    for (mode, btn) in rg_btns {
        let upd = updating.clone();
        let cur = current_cfg.clone();
        let ap = apply_cfg.clone();
        btn.connect_toggled(move |b| {
            if !upd.get() && b.is_active() {
                let mut cfg = cur.borrow().clone();
                cfg.rg_mode = mode;
                ap(cfg, true);
            }
        });
    }
    {
        let upd = updating.clone();
        let cur = current_cfg.clone();
        let ap = apply_cfg.clone();
        rg_pre_scale.connect_value_changed(move |sc| {
            if !upd.get() {
                let mut cfg = cur.borrow().clone();
                cfg.rg_preamp_db = sc.value();
                ap(cfg, false);
            }
        });
    }
    {
        let upd = updating.clone();
        let cur = current_cfg.clone();
        let ap = apply_cfg.clone();
        rg_fb_scale.connect_value_changed(move |sc| {
            if !upd.get() {
                let mut cfg = cur.borrow().clone();
                cfg.rg_fallback_db = sc.value();
                ap(cfg, false);
            }
        });
    }
    {
        let upd = updating.clone();
        let cur = current_cfg.clone();
        let ap = apply_cfg.clone();
        chk_limiter.connect_toggled(move |b| {
            if !upd.get() {
                let mut cfg = cur.borrow().clone();
                cfg.limiter_enabled = b.is_active();
                ap(cfg, true);
            }
        });
    }

    // Flush pending slider edits on popover close; refresh telemetry & theme when opened
    {
        let sm = state_mgr.clone();
        let cur = current_cfg.clone();
        let sync = sync_ui.clone();
        let glyph_w = glyph.downgrade();
        pop.connect_visible_notify(move |p| {
            if p.is_visible() {
                sync(&cur.borrow(), i18n::current());
            } else {
                sm.flush_if_dirty();
            }
            if let Some(g) = glyph_w.upgrade() {
                g.queue_draw();
            }
        });
    }

    // Periodic refresh while open / track change updates live ReplayGain badge & glyph theme
    {
        let last_ver = Cell::new(audio.metadata_version());
        let a_ref = audio.clone();
        let cur = current_cfg.clone();
        let sync = sync_ui.clone();
        let mb_weak = menu_btn.downgrade();
        glib::timeout_add_local(std::time::Duration::from_millis(500), move || {
            let Some(_mb) = mb_weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let v = a_ref.metadata_version();
            if v != last_ver.get() {
                last_ver.set(v);
                sync(&cur.borrow(), i18n::current());
            }
            glib::ControlFlow::Continue
        });
    }
    {
        let cur = current_cfg.clone();
        let sync = sync_ui.clone();
        i18n::connect(&menu_btn, move |lang| {
            sync(&cur.borrow(), lang);
        });
    }

    menu_btn
}
