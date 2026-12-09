//! Aba de álbuns e músicas recém-adicionadas com decodificação assíncrona e busca integrada.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use gtk::Orientation;

use crate::audio::AudioEngine;
use crate::library::{self, RecentAlbumItem, RecentCatalog};
use crate::{i18n, now_playing, search, thumb_cache};

const MAX_RECENT_ALBUMS: usize = 24;
const MAX_RECENT_TRACKS: usize = 60;

fn current_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Constrói a página "Recém-adicionadas" com álbuns recentes, faixas recentes e detalhe inline.
pub fn recent_library_view(
    audio: &Arc<AudioEngine>,
    search_hub: &search::SearchHub,
    paths: Vec<PathBuf>,
) -> gtk::Widget {
    let navigation = gtk::Stack::new();
    navigation.set_widget_name("recent-navigation");
    navigation.set_transition_type(gtk::StackTransitionType::Crossfade);
    navigation.set_transition_duration(160);
    navigation.set_hexpand(true);
    navigation.set_vexpand(true);

    let scroll = gtk::ScrolledWindow::new();
    scroll.set_vscrollbar_policy(gtk::PolicyType::Automatic);
    scroll.set_hscrollbar_policy(gtk::PolicyType::Never);
    scroll.set_hexpand(true);
    scroll.set_vexpand(true);

    let page = gtk::Box::new(Orientation::Vertical, 18);
    page.set_margin_start(28);
    page.set_margin_end(28);
    page.set_margin_top(16);
    page.set_margin_bottom(28);
    scroll.set_child(Some(&page));

    navigation.add_named(&scroll, Some("browse"));
    navigation.set_visible_child_name("browse");

    let search_nav = search_hub.clone();
    let nav_search_weak = navigation.downgrade();
    search_hub.connect(&navigation, move || {
        let q = search_nav.query();
        if !q.trim().is_empty() {
            if let Some(nav) = nav_search_weak.upgrade() {
                if nav.visible_child_name().as_deref() == Some("detail") {
                    nav.set_visible_child_name("browse");
                }
            }
        }
    });

    if paths.is_empty() {
        let empty = gtk::Label::new(None);
        i18n::bind_label(&empty, |l| {
            i18n::pick_for(
                l,
                "No tracks in your library yet. Open Settings to select a music folder.",
                "Nenhuma faixa na biblioteca ainda. Abra Configurações para escolher uma pasta.",
            )
        });
        empty.add_css_class("bottom-artist-title");
        empty.set_wrap(true);
        empty.set_margin_top(48);
        empty.set_xalign(0.0);
        page.append(&empty);
        return navigation.upcast();
    }

    // Cabeçalho da aba
    let top_row = gtk::Box::new(Orientation::Horizontal, 12);
    top_row.add_css_class("recent-header-bar");

    let summary_box = gtk::Box::new(Orientation::Vertical, 3);
    summary_box.set_hexpand(true);
    let summary_title = gtk::Label::new(None);
    summary_title.set_xalign(0.0);
    summary_title.add_css_class("recent-hero-title");
    i18n::bind_label(&summary_title, |l| {
        i18n::pick_for(l, "Fresh additions on disk", "Últimas adições no disco")
    });
    let counts_lbl = gtk::Label::new(None);
    counts_lbl.set_xalign(0.0);
    counts_lbl.add_css_class("recent-hero-sub");
    summary_box.append(&summary_title);
    summary_box.append(&counts_lbl);

    let play_recent_btn = gtk::Button::new();
    play_recent_btn.set_widget_name("recent-play-all");
    play_recent_btn.add_css_class("play-album-button");
    play_recent_btn.set_valign(gtk::Align::Center);
    play_recent_btn.set_sensitive(false);
    let play_btn_box = gtk::Box::new(Orientation::Horizontal, 8);
    let play_icon = gtk::Image::from_icon_name("media-playback-start-symbolic");
    let play_lbl = gtk::Label::new(None);
    i18n::bind_label(&play_lbl, |l| {
        i18n::pick_for(l, "Play recent", "Tocar recentes")
    });
    play_btn_box.append(&play_icon);
    play_btn_box.append(&play_lbl);
    play_recent_btn.set_child(Some(&play_btn_box));
    i18n::bind_tooltip(&play_recent_btn, |l| {
        i18n::pick_for(
            l,
            "Queue and play recently added tracks",
            "Enfileirar e tocar faixas recém-adicionadas",
        )
    });

    top_row.append(&summary_box);
    top_row.append(&play_recent_btn);
    page.append(&top_row);

    let loading_lbl = gtk::Label::new(None);
    loading_lbl.set_xalign(0.0);
    loading_lbl.add_css_class("bottom-artist-title");
    i18n::bind_label(&loading_lbl, |l| {
        i18n::pick_for(
            l,
            "Sorting recent additions by date…",
            "Ordenando adições recentes por data…",
        )
    });
    page.append(&loading_lbl);

    // Seção de álbuns recentes
    let albums_section = gtk::Box::new(Orientation::Vertical, 10);
    albums_section.set_visible(false);
    let albums_heading = gtk::Label::new(None);
    albums_heading.set_xalign(0.0);
    albums_heading.add_css_class("recent-section-title");
    i18n::bind_label(&albums_heading, |l| {
        i18n::pick_for(l, "Recently Added Albums", "Álbuns Recém-adicionados")
    });
    albums_section.append(&albums_heading);

    let albums_grid = gtk::FlowBox::new();
    albums_grid.set_widget_name("recent-albums-grid");
    albums_grid.set_column_spacing(16);
    albums_grid.set_row_spacing(18);
    albums_grid.set_min_children_per_line(2);
    albums_grid.set_max_children_per_line(6);
    albums_grid.set_homogeneous(true);
    albums_grid.set_selection_mode(gtk::SelectionMode::None);
    albums_section.append(&albums_grid);
    page.append(&albums_section);

    // Seção de músicas recentes
    let tracks_section = gtk::Box::new(Orientation::Vertical, 10);
    tracks_section.set_visible(false);
    tracks_section.set_margin_top(6);
    let tracks_heading = gtk::Label::new(None);
    tracks_heading.set_xalign(0.0);
    tracks_heading.add_css_class("recent-section-title");
    i18n::bind_label(&tracks_heading, |l| {
        i18n::pick_for(l, "Recently Added Tracks", "Músicas Recém-adicionadas")
    });
    tracks_section.append(&tracks_heading);

    let tracks_list = gtk::ListBox::new();
    tracks_list.set_widget_name("recent-tracks-list");
    tracks_list.add_css_class("library-list");
    tracks_list.set_selection_mode(gtk::SelectionMode::None);
    tracks_section.append(&tracks_list);
    page.append(&tracks_section);

    let no_results_lbl = gtk::Label::new(None);
    no_results_lbl.set_visible(false);
    no_results_lbl.set_xalign(0.0);
    no_results_lbl.set_margin_top(24);
    no_results_lbl.add_css_class("bottom-artist-title");
    i18n::bind_label(&no_results_lbl, |l| {
        i18n::pick_for(
            l,
            "No recent albums or tracks match your search.",
            "Nenhum álbum ou música recente corresponde à busca.",
        )
    });
    page.append(&no_results_lbl);

    let loaded_catalog: Rc<RefCell<Option<(RecentCatalog, u64)>>> = Rc::new(RefCell::new(None));
    let album_cards: Rc<RefCell<Vec<(gtk::FlowBoxChild, RecentAlbumItem)>>> =
        Rc::new(RefCell::new(Vec::new()));
    let track_rows: Rc<RefCell<Vec<(gtk::Widget, PathBuf)>>> = Rc::new(RefCell::new(Vec::new()));

    // Ação de "Tocar recentes" respeitando filtro atual
    {
        let play_audio = audio.clone();
        let play_search = search_hub.clone();
        let play_cat = loaded_catalog.clone();
        play_recent_btn.connect_clicked(move |_| {
            let guard = play_cat.borrow();
            let Some((ref cat, _)) = *guard else {
                return;
            };
            let q = play_search.query();
            let q = q.trim();
            let queue_paths: Vec<PathBuf> = if q.is_empty() {
                cat.tracks.iter().map(|t| t.path.clone()).collect()
            } else {
                cat.tracks
                    .iter()
                    .filter(|t| search::track_matches(&t.path, q))
                    .map(|t| t.path.clone())
                    .collect()
            };
            if !queue_paths.is_empty() {
                let _ = play_audio.play_album(&queue_paths, 0);
            }
        });
    }

    let update_counts_text = {
        let counts_weak = counts_lbl.downgrade();
        move |album_count: usize, track_count: usize, lang: i18n::Language| {
            let Some(lbl) = counts_weak.upgrade() else {
                return;
            };
            let text = match lang {
                i18n::Language::En => format!("{album_count} albums · {track_count} tracks"),
                i18n::Language::PtBr => format!("{album_count} álbuns · {track_count} faixas"),
            };
            lbl.set_text(&text);
        }
    };

    let apply_filter: Rc<dyn Fn()> = {
        let filter_search = search_hub.clone();
        let cards_ref = album_cards.clone();
        let rows_ref = track_rows.clone();
        let albums_sec_weak = albums_section.downgrade();
        let tracks_sec_weak = tracks_section.downgrade();
        let no_res_weak = no_results_lbl.downgrade();
        let play_btn_weak = play_recent_btn.downgrade();
        let counts_fn = update_counts_text.clone();
        Rc::new(move || {
            let q = filter_search.query();
            let trimmed = q.trim();
            let mut visible_albums = 0_usize;
            for (child, item) in cards_ref.borrow().iter() {
                let matches = trimmed.is_empty() || search::album_matches(&item.album, trimmed);
                child.set_visible(matches);
                if matches {
                    visible_albums += 1;
                }
            }
            let mut visible_tracks = 0_usize;
            for (row, path) in rows_ref.borrow().iter() {
                let matches = trimmed.is_empty() || search::track_matches(path, trimmed);
                row.set_visible(matches);
                if matches {
                    visible_tracks += 1;
                }
            }
            if let Some(sec) = albums_sec_weak.upgrade() {
                sec.set_visible(visible_albums > 0);
            }
            if let Some(sec) = tracks_sec_weak.upgrade() {
                sec.set_visible(visible_tracks > 0);
            }
            if let Some(lbl) = no_res_weak.upgrade() {
                lbl.set_visible(visible_albums == 0 && visible_tracks == 0);
            }
            if let Some(btn) = play_btn_weak.upgrade() {
                btn.set_sensitive(visible_tracks > 0);
            }
            counts_fn(visible_albums, visible_tracks, i18n::current());
        })
    };

    {
        let cb = apply_filter.clone();
        search_hub.connect(&page, move || {
            cb();
        });
    }
    {
        let counts_fn = update_counts_text.clone();
        let cards_ref = album_cards.clone();
        let rows_ref = track_rows.clone();
        i18n::connect(&counts_lbl, move |lang| {
            let a_vis = cards_ref
                .borrow()
                .iter()
                .filter(|(w, _)| w.is_visible())
                .count();
            let t_vis = rows_ref
                .borrow()
                .iter()
                .filter(|(w, _)| w.is_visible())
                .count();
            if a_vis > 0 || t_vis > 0 {
                counts_fn(a_vis, t_vis, lang);
            }
        });
    }

    // Carregamento assíncrono em thread de trabalho (zero bloqueio no main loop GTK)
    let page_weak = page.downgrade();
    let loading_weak = loading_lbl.downgrade();
    let grid_weak = albums_grid.downgrade();
    let list_weak = tracks_list.downgrade();
    let nav_weak = navigation.downgrade();
    let audio_bg = audio.clone();
    let loaded_cat_ref = loaded_catalog.clone();
    let cards_store = album_cards.clone();
    let rows_store = track_rows.clone();
    let filter_cb = apply_filter.clone();

    glib::MainContext::default().spawn_local(async move {
        let Ok(catalog) = gtk::gio::spawn_blocking(move || {
            library::build_recent_catalog(paths, MAX_RECENT_ALBUMS, MAX_RECENT_TRACKS)
        })
        .await
        else {
            return;
        };

        let Some(_page) = page_weak.upgrade() else {
            return;
        };
        if let Some(lbl) = loading_weak.upgrade() {
            lbl.set_visible(false);
        }

        let now_secs = current_unix_secs();
        *loaded_cat_ref.borrow_mut() = Some((catalog.clone(), now_secs));

        let mut pictures = Vec::new();
        let mut cover_sources = Vec::new();

        if let Some(grid) = grid_weak.upgrade() {
            let mut created_cards = Vec::with_capacity(catalog.albums.len());
            for item in &catalog.albums {
                let album = &item.album;
                let Some(first_track) = album.tracks.first() else {
                    continue;
                };
                let (card_widget, button, picture) =
                    build_recent_album_card(item, now_secs, &audio_bg, &nav_weak);
                let flow_child = gtk::FlowBoxChild::new();
                flow_child.set_focusable(false);
                flow_child.set_child(Some(&card_widget));
                grid.insert(&flow_child, -1);

                let _ = button;
                pictures.push(picture.downgrade());
                cover_sources.push(first_track.clone());
                created_cards.push((flow_child, item.clone()));
            }
            *cards_store.borrow_mut() = created_cards;
        }

        if let Some(list) = list_weak.upgrade() {
            let queue_paths: Rc<Vec<PathBuf>> =
                Rc::new(catalog.tracks.iter().map(|t| t.path.clone()).collect());
            let mut created_rows = Vec::with_capacity(catalog.tracks.len());
            for (idx, item) in catalog.tracks.iter().enumerate() {
                let row = crate::track_row_in_queue_with_tag(
                    &audio_bg,
                    item.path.clone(),
                    false,
                    Some((queue_paths.clone(), idx)),
                    Some((item.added_secs, now_secs)),
                );
                list.append(&row);
                created_rows.push((row, item.path.clone()));
            }
            *rows_store.borrow_mut() = created_rows;
        }

        filter_cb();

        if !pictures.is_empty() {
            spawn_recent_cover_decoder(pictures, cover_sources);
        }
    });

    navigation.upcast()
}

fn build_recent_album_card(
    item: &RecentAlbumItem,
    now_secs: u64,
    audio: &Arc<AudioEngine>,
    nav_weak: &glib::WeakRef<gtk::Stack>,
) -> (gtk::Widget, gtk::Button, gtk::Picture) {
    let album = &item.album;
    let added_secs = item.added_secs;

    let card = gtk::Box::new(Orientation::Vertical, 8);
    card.add_css_class("recent-album-card");
    card.set_halign(gtk::Align::Center);
    card.set_valign(gtk::Align::Start);
    card.set_width_request(200);

    let button = gtk::Button::new();
    button.add_css_class("album-cover-button");
    button.set_size_request(196, 196);
    button.set_halign(gtk::Align::Center);
    button.set_valign(gtk::Align::Start);
    button.set_overflow(gtk::Overflow::Hidden);

    let tooltip = match (album.artist.as_str(), album.year) {
        (artist, Some(y)) if !i18n::is_unknown_artist(artist) => {
            format!("{artist} — {} ({y})", album.title)
        }
        (artist, None) if !i18n::is_unknown_artist(artist) => {
            format!("{artist} — {}", album.title)
        }
        (_, Some(y)) => format!("{} ({y})", album.title),
        _ => album.title.clone(),
    };
    button.set_tooltip_text(Some(&tooltip));
    button.update_property(&[gtk::accessible::Property::Label(&format!(
        "{} {}",
        i18n::pick("Open album", "Abrir álbum"),
        album.title
    ))]);

    let square = gtk::AspectFrame::new(0.5, 0.5, 1.0, false);
    let overlay = gtk::Overlay::new();
    let placeholder = gtk::Image::from_icon_name("media-optical-symbolic");
    placeholder.set_pixel_size(52);
    placeholder.add_css_class("album-cover-placeholder");
    overlay.set_child(Some(&placeholder));

    let picture = gtk::Picture::new();
    picture.set_can_shrink(true);
    picture.set_content_fit(gtk::ContentFit::Cover);
    picture.set_hexpand(true);
    picture.set_vexpand(true);
    overlay.add_overlay(&picture);

    let indicator = gtk::Image::from_icon_name("media-playback-start-symbolic");
    indicator.set_pixel_size(14);
    indicator.set_halign(gtk::Align::End);
    indicator.set_valign(gtk::Align::Start);
    indicator.set_margin_top(10);
    indicator.set_margin_end(10);
    indicator.set_can_target(false);
    indicator.add_css_class("album-playback-indicator");
    overlay.add_overlay(&indicator);

    if added_secs > 0 {
        let age_pill = gtk::Label::new(Some(&library::format_relative_added(
            added_secs,
            now_secs,
            i18n::current(),
        )));
        age_pill.add_css_class("recent-age-pill");
        age_pill.set_halign(gtk::Align::Start);
        age_pill.set_valign(gtk::Align::End);
        age_pill.set_margin_start(8);
        age_pill.set_margin_bottom(8);
        age_pill.set_can_target(false);
        let pill_weak = age_pill.downgrade();
        i18n::connect(&age_pill, move |lang| {
            if let Some(p) = pill_weak.upgrade() {
                p.set_text(&library::format_relative_added(added_secs, now_secs, lang));
            }
        });
        overlay.add_overlay(&age_pill);
    }

    now_playing::register_album(&button, &indicator, &album.folder, &album.title);
    square.set_child(Some(&overlay));
    button.set_child(Some(&square));

    let engine = audio.clone();
    let album_tracks = Rc::new(album.tracks.clone());
    let album_name = album.title.clone();
    let nav = nav_weak.clone();
    let cover_weak = picture.downgrade();
    button.connect_clicked(move |_| {
        if let Some(navigation) = nav.upgrade() {
            if let Some(previous) = navigation.child_by_name("detail") {
                navigation.remove(&previous);
            }
            let detail = crate::album_detail(
                &engine,
                &album_name,
                album_tracks.clone(),
                cover_weak.upgrade().as_ref(),
                &navigation,
            );
            navigation.add_named(&detail, Some("detail"));
            navigation.set_visible_child_name("detail");
        }
    });

    let title_lbl = gtk::Label::new(Some(&album.title));
    title_lbl.add_css_class("recent-album-title");
    title_lbl.set_xalign(0.0);
    title_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
    title_lbl.set_max_width_chars(22);

    let sub_text = if !i18n::is_unknown_artist(&album.artist) {
        album.artist.clone()
    } else if let Some(year) = album.year {
        year.to_string()
    } else {
        i18n::pick("Unknown Artist", "Artista Desconhecido").to_string()
    };
    let sub_lbl = gtk::Label::new(Some(&sub_text));
    sub_lbl.add_css_class("recent-album-sub");
    sub_lbl.set_xalign(0.0);
    sub_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
    sub_lbl.set_max_width_chars(24);

    card.append(&button);
    card.append(&title_lbl);
    card.append(&sub_lbl);

    (card.upcast(), button, picture)
}

fn spawn_recent_cover_decoder(pictures: Vec<glib::WeakRef<gtk::Picture>>, sources: Vec<PathBuf>) {
    let (sender, receiver) = std::sync::mpsc::sync_channel(16);
    std::thread::spawn(move || {
        for (index, source) in sources.into_iter().enumerate() {
            let Some(path) = crate::audio::find_cover(&source) else {
                continue;
            };
            let Some(image) = thumb_cache::load_cached_thumbnail(&path, 256) else {
                continue;
            };
            let thumbnail = (
                index,
                image.width(),
                image.height(),
                image.rowstride() as usize,
                image.has_alpha(),
                image.read_pixel_bytes().to_vec(),
            );
            if sender.send(thumbnail).is_err() {
                break;
            }
        }
    });

    glib::timeout_add_local(std::time::Duration::from_millis(25), move || {
        if pictures.iter().all(|p| p.upgrade().is_none()) {
            return glib::ControlFlow::Break;
        }
        for _ in 0..8 {
            match receiver.try_recv() {
                Ok((index, width, height, stride, alpha, pixels)) => {
                    if let Some(picture) = pictures[index].upgrade() {
                        let format = if alpha {
                            gdk::MemoryFormat::R8g8b8a8
                        } else {
                            gdk::MemoryFormat::R8g8b8
                        };
                        let bytes = glib::Bytes::from_owned(pixels);
                        let texture =
                            gdk::MemoryTexture::new(width, height, format, &bytes, stride);
                        picture.set_paintable(Some(&texture));
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    return glib::ControlFlow::Break
                }
            }
        }
        glib::ControlFlow::Continue
    });
}
