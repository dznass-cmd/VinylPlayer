//! Ordenação dos álbuns e extração de metadados sem carregar nem reproduzir faixas.
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::i18n::Language;

#[allow(dead_code)]
pub type AlbumGroups = BTreeMap<PathBuf, Vec<PathBuf>>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrackTags {
    pub title: Option<String>,
    pub performer: Option<String>,
    pub disc: Option<u32>,
    pub track: Option<u32>,
    pub album: Option<String>,
    pub artist: Option<String>,
    pub year: Option<u32>,
    pub genre: Option<String>,
    pub bpm: Option<u32>,
    pub initial_key: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlbumMetadata {
    pub folder: PathBuf,
    pub title: String,
    pub artist: String,
    pub year: Option<u32>,
    pub tracks: Vec<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AlbumSortMode {
    #[default]
    TitleAsc,
    TitleDesc,
    ArtistAsc,
    YearDesc,
    YearAsc,
}

pub fn parse_year(value: &str) -> Option<u32> {
    let bytes = value.trim().as_bytes();
    for i in 0..bytes.len().saturating_sub(3) {
        if bytes[i..i + 4].iter().all(|b| b.is_ascii_digit()) {
            if let Ok(y) = std::str::from_utf8(&bytes[i..i + 4])
                .unwrap()
                .parse::<u32>()
            {
                if (1000..=3000).contains(&y) {
                    return Some(y);
                }
            }
        }
    }
    None
}

fn number(value: &str) -> Option<u32> {
    value
        .split('/')
        .next()?
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|n| *n > 0)
}

fn parse_bpm_value(value: &str) -> Option<u32> {
    let cleaned = value
        .trim()
        .trim_end_matches(|c: char| !c.is_ascii_digit() && c != '.' && c != ',')
        .replace(',', ".");
    let parsed = cleaned.parse::<f64>().ok()?;
    if parsed.is_finite() && (25.0..=300.0).contains(&parsed) {
        Some(parsed.round() as u32)
    } else {
        None
    }
}

pub fn parse_tags(text: &str) -> TrackTags {
    let mut tags = TrackTags::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().trim_start_matches("TAG:").to_ascii_lowercase();
        let value = value.trim();
        match key.as_str() {
            "title" if !value.is_empty() && tags.title.is_none() => {
                tags.title = Some(value.to_string());
            }
            "disc" | "discnumber" => tags.disc = tags.disc.or_else(|| number(value)),
            "track" | "tracknumber" => tags.track = tags.track.or_else(|| number(value)),
            "album" => {
                if !value.is_empty() && tags.album.is_none() {
                    tags.album = Some(value.to_string());
                }
            }
            "album_artist" | "albumartist" => {
                if !value.is_empty() {
                    tags.artist = Some(value.to_string());
                }
            }
            "artist" => {
                if !value.is_empty() && tags.performer.is_none() {
                    tags.performer = Some(value.to_string());
                }
                if !value.is_empty() && tags.artist.is_none() {
                    tags.artist = Some(value.to_string());
                }
            }
            "date" | "year" if tags.year.is_none() => {
                tags.year = parse_year(value);
            }
            "genre" if !value.is_empty() && tags.genre.is_none() => {
                tags.genre = Some(value.to_string());
            }
            "bpm" | "tbpm" | "tempo" | "fbpm" if tags.bpm.is_none() => {
                tags.bpm = parse_bpm_value(value);
            }
            "initialkey" | "initial_key" | "tkey" | "key"
                if !value.is_empty() && tags.initial_key.is_none() =>
            {
                tags.initial_key = Some(value.to_string());
            }
            _ => {}
        }
    }
    tags
}

fn cache_info(path: &Path) -> (Option<String>, PathBuf) {
    let stamp = std::fs::metadata(path).ok().and_then(|m| {
        let time = m
            .modified()
            .ok()?
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?;
        Some(format!(
            "v4 {} {} {}",
            m.len(),
            time.as_secs(),
            time.subsec_nanos()
        ))
    });
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut hash);
    let cache = glib::user_cache_dir()
        .join("vinylplayer/track-order")
        .join(format!("{:x}.txt", hash.finish()));
    (stamp, cache)
}

pub fn read_cached_tags(path: &Path) -> Option<TrackTags> {
    let (stamp, cache) = cache_info(path);
    let stamp = stamp?;
    let saved = std::fs::read_to_string(&cache).ok()?;
    let (saved_stamp, tags) = saved.split_once('\n')?;
    if saved_stamp == stamp || saved_stamp.strip_prefix("v3 ") == stamp.strip_prefix("v4 ") {
        Some(parse_tags(tags))
    } else {
        None
    }
}

pub fn read_order(path: &Path) -> TrackTags {
    let (stamp, cache) = cache_info(path);
    if let (Some(stamp), Ok(saved)) = (&stamp, std::fs::read_to_string(&cache)) {
        if let Some((saved_stamp, tags)) = saved.split_once('\n') {
            if saved_stamp == stamp {
                return parse_tags(tags);
            }
        }
    }
    let output = std::process::Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-threads",
            "1",
            "-show_entries",
            "format_tags=title,track,tracknumber,disc,discnumber,album,artist,album_artist,albumartist,date,year,genre,bpm,tbpm,tempo,fbpm,initialkey,initial_key,tkey,key:stream_tags=title,track,tracknumber,disc,discnumber,album,artist,album_artist,albumartist,date,year,genre,bpm,tbpm,tempo,fbpm,initialkey,initial_key,tkey,key",
            "-of",
            "default=noprint_wrappers=1",
            "-i",
        ])
        .arg(path)
        .output();
    let Ok(output) = output else {
        return TrackTags::default();
    };
    if !output.status.success() {
        return TrackTags::default();
    }
    let tags = String::from_utf8_lossy(&output.stdout);
    let parsed = parse_tags(&tags);
    if let Some(stamp) = stamp {
        if let Some(parent) = cache.parent() {
            if std::fs::create_dir_all(parent).is_ok() {
                let temporary = cache.with_extension(format!("{}.tmp", std::process::id()));
                if std::fs::write(&temporary, format!("{stamp}\n{tags}")).is_ok() {
                    let _ = std::fs::rename(temporary, cache);
                }
            }
        }
    }
    parsed
}

pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i].is_ascii_digit() && b[j].is_ascii_digit() {
            let (start_i, start_j) = (i, j);
            while i < a.len() && a[i].is_ascii_digit() {
                i += 1;
            }
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            let mut x = &a[start_i..i];
            let mut y = &b[start_j..j];
            while x.first() == Some(&b'0') {
                x = &x[1..];
            }
            while y.first() == Some(&b'0') {
                y = &y[1..];
            }
            let result = x.len().cmp(&y.len()).then_with(|| x.cmp(y));
            if result != Ordering::Equal {
                return result;
            }
        } else {
            let result = a[i].cmp(&b[j]);
            if result != Ordering::Equal {
                return result;
            }
            i += 1;
            j += 1;
        }
    }
    (a.len() - i).cmp(&(b.len() - j))
}

pub fn order_tracks(
    tracks: Vec<PathBuf>,
    read: impl Fn(&Path) -> TrackTags,
) -> (Vec<PathBuf>, Option<TrackTags>) {
    let mut album_tags: Option<TrackTags> = None;
    let mut entries: Vec<_> = tracks
        .into_iter()
        .map(|path| {
            let tags = read(&path);
            if album_tags.is_none()
                && (tags.album.is_some() || tags.artist.is_some() || tags.year.is_some())
            {
                album_tags = Some(tags.clone());
            }
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase();
            (path, tags, name)
        })
        .collect();
    if album_tags.is_none() {
        if let Some((_, first_tags, _)) = entries.first() {
            album_tags = Some(first_tags.clone());
        }
    }
    entries.sort_by(|a, b| {
        a.1.disc
            .unwrap_or(1)
            .cmp(&b.1.disc.unwrap_or(1))
            .then_with(|| a.1.track.is_none().cmp(&b.1.track.is_none()))
            .then_with(|| a.1.track.cmp(&b.1.track))
            .then_with(|| natural_cmp(&a.2, &b.2))
            .then_with(|| a.0.cmp(&b.0))
    });
    (
        entries.into_iter().map(|(path, _, _)| path).collect(),
        album_tags,
    )
}

pub fn compare_albums(a: &AlbumMetadata, b: &AlbumMetadata, mode: AlbumSortMode) -> Ordering {
    match mode {
        AlbumSortMode::TitleAsc => natural_cmp(&a.title, &b.title)
            .then_with(|| natural_cmp(&a.artist, &b.artist))
            .then_with(|| a.folder.cmp(&b.folder)),
        AlbumSortMode::TitleDesc => natural_cmp(&b.title, &a.title)
            .then_with(|| natural_cmp(&b.artist, &a.artist))
            .then_with(|| b.folder.cmp(&a.folder)),
        AlbumSortMode::ArtistAsc => natural_cmp(&a.artist, &b.artist)
            .then_with(|| natural_cmp(&a.title, &b.title))
            .then_with(|| b.year.cmp(&a.year))
            .then_with(|| a.folder.cmp(&b.folder)),
        AlbumSortMode::YearDesc => match (a.year, b.year) {
            (Some(ya), Some(yb)) => yb
                .cmp(&ya)
                .then_with(|| natural_cmp(&a.title, &b.title))
                .then_with(|| a.folder.cmp(&b.folder)),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => natural_cmp(&a.title, &b.title).then_with(|| a.folder.cmp(&b.folder)),
        },
        AlbumSortMode::YearAsc => match (a.year, b.year) {
            (Some(ya), Some(yb)) => ya
                .cmp(&yb)
                .then_with(|| natural_cmp(&a.title, &b.title))
                .then_with(|| a.folder.cmp(&b.folder)),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => natural_cmp(&a.title, &b.title).then_with(|| a.folder.cmp(&b.folder)),
        },
    }
}

pub fn sort_albums(albums: &mut [AlbumMetadata], mode: AlbumSortMode) {
    albums.sort_by(|a, b| compare_albums(a, b, mode));
}

pub fn load_album_metadata(paths: Vec<PathBuf>) -> Vec<AlbumMetadata> {
    let mut groups: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
    for path in paths {
        if let Some(folder) = path.parent() {
            groups.entry(folder.to_path_buf()).or_default().push(path);
        }
    }
    let mut batches: Vec<Vec<_>> = (0..4).map(|_| Vec::new()).collect();
    for (index, group) in groups.into_iter().enumerate() {
        batches[index % 4].push(group);
    }
    let mut albums: Vec<AlbumMetadata> = std::thread::scope(|scope| {
        let workers: Vec<_> = batches
            .into_iter()
            .map(|batch| {
                scope.spawn(move || {
                    batch
                        .into_iter()
                        .map(|(folder, tracks)| {
                            let (sorted_tracks, tags) = order_tracks(tracks, read_order);
                            let title =
                                tags.as_ref()
                                    .and_then(|t| t.album.clone())
                                    .unwrap_or_else(|| {
                                        folder
                                            .file_name()
                                            .and_then(|n| n.to_str())
                                            .unwrap_or("Unknown Album")
                                            .to_string()
                                    });
                            let artist = tags
                                .as_ref()
                                .and_then(|t| t.artist.clone())
                                .unwrap_or_else(|| {
                                    folder
                                        .parent()
                                        .and_then(|p| p.file_name())
                                        .and_then(|n| n.to_str())
                                        .filter(|n| {
                                            *n != "music"
                                                && *n != "Albums"
                                                && *n != "Músicas"
                                                && *n != "Tracks"
                                        })
                                        .unwrap_or("Unknown Artist")
                                        .to_string()
                                });
                            let year = tags.as_ref().and_then(|t| t.year);
                            AlbumMetadata {
                                folder,
                                title,
                                artist,
                                year,
                                tracks: sorted_tracks,
                            }
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .filter_map(|worker| worker.join().ok())
            .flatten()
            .collect()
    });
    sort_albums(&mut albums, AlbumSortMode::TitleAsc);
    albums
}

#[allow(dead_code)]
pub fn ordered_albums(paths: Vec<PathBuf>) -> AlbumGroups {
    let albums = load_album_metadata(paths);
    albums
        .into_iter()
        .map(|meta| (meta.folder, meta.tracks))
        .collect()
}

/// Faixa ordenada para a aba de recém-adicionadas com timestamp Unix (segundos).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentTrackItem {
    pub path: PathBuf,
    pub added_secs: u64,
}

/// Álbum ordenado para a aba de recém-adicionadas pela sua faixa mais nova.
#[derive(Clone, Debug, PartialEq)]
pub struct RecentAlbumItem {
    pub album: AlbumMetadata,
    pub added_secs: u64,
}

/// Catálogo combinado de álbuns e faixas recém-adicionadas em ordem decrescente de data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecentCatalog {
    pub albums: Vec<RecentAlbumItem>,
    pub tracks: Vec<RecentTrackItem>,
}

fn system_time_to_secs(time: std::io::Result<SystemTime>) -> u64 {
    time.ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Extrai o instante em que a faixa entrou/foi atualizada no disco (`max(created, modified)`).
///
/// Usar o máximo entre `btime` e `mtime` garante que cópias preservando data original
/// (`cp -a`, arquivos descompactados) e gravações/downloads novos subam para o topo.
pub fn file_added_timestamp_secs(path: &Path) -> u64 {
    let Ok(meta) = std::fs::metadata(path) else {
        return 0;
    };
    let modified = system_time_to_secs(meta.modified());
    let created = system_time_to_secs(meta.created());
    created.max(modified)
}

/// Constrói o catálogo de recém-adicionados usando timestamps reais do sistema de arquivos.
pub fn build_recent_catalog(
    paths: Vec<PathBuf>,
    max_albums: usize,
    max_tracks: usize,
) -> RecentCatalog {
    build_recent_catalog_with_timestamps(paths, file_added_timestamp_secs, max_albums, max_tracks)
}

/// Constrói o catálogo de recém-adicionados com leitor de timestamp injetável (ideal para testes).
pub fn build_recent_catalog_with_timestamps<F>(
    paths: Vec<PathBuf>,
    timestamp_fn: F,
    max_albums: usize,
    max_tracks: usize,
) -> RecentCatalog
where
    F: Fn(&Path) -> u64,
{
    if paths.is_empty() {
        return RecentCatalog::default();
    }

    let mut timestamps: HashMap<PathBuf, u64> = HashMap::with_capacity(paths.len());
    for p in &paths {
        let ts = timestamp_fn(p);
        timestamps.insert(p.clone(), ts);
    }

    let mut tracks: Vec<RecentTrackItem> = paths
        .iter()
        .map(|p| RecentTrackItem {
            path: p.clone(),
            added_secs: *timestamps.get(p).unwrap_or(&0),
        })
        .collect();

    tracks.sort_by(|a, b| {
        b.added_secs
            .cmp(&a.added_secs)
            .then_with(|| {
                let an = a
                    .path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default();
                let bn = b
                    .path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default();
                natural_cmp(an, bn)
            })
            .then_with(|| a.path.cmp(&b.path))
    });
    if tracks.len() > max_tracks {
        tracks.truncate(max_tracks);
    }

    let album_metas = load_album_metadata(paths);
    let mut albums: Vec<RecentAlbumItem> = album_metas
        .into_iter()
        .map(|album| {
            let latest = album
                .tracks
                .iter()
                .filter_map(|t| timestamps.get(t).copied())
                .max()
                .unwrap_or(0);
            RecentAlbumItem {
                album,
                added_secs: latest,
            }
        })
        .collect();

    albums.sort_by(|a, b| {
        b.added_secs
            .cmp(&a.added_secs)
            .then_with(|| compare_albums(&a.album, &b.album, AlbumSortMode::TitleAsc))
    });
    if albums.len() > max_albums {
        albums.truncate(max_albums);
    }

    RecentCatalog { albums, tracks }
}

/// Formata idade relativa compacta para badges de recém-adicionadas em EN e PT-BR.
pub fn format_relative_added(added_secs: u64, now_secs: u64, lang: Language) -> String {
    if added_secs == 0 {
        return String::new();
    }
    let delta = now_secs.saturating_sub(added_secs);
    if delta < 60 {
        return match lang {
            Language::En => "Just now".to_string(),
            Language::PtBr => "Agora".to_string(),
        };
    }
    let mins = delta / 60;
    if mins < 60 {
        return match lang {
            Language::En => format!("{mins}m ago"),
            Language::PtBr => format!("Há {mins} min"),
        };
    }
    let hours = delta / 3_600;
    if hours < 24 {
        return match lang {
            Language::En => format!("{hours}h ago"),
            Language::PtBr => format!("Há {hours}h"),
        };
    }
    let days = delta / 86_400;
    if days == 1 {
        return match lang {
            Language::En => "Yesterday".to_string(),
            Language::PtBr => "Ontem".to_string(),
        };
    }
    if days < 7 {
        return match lang {
            Language::En => format!("{days}d ago"),
            Language::PtBr => format!("Há {days}d"),
        };
    }
    let weeks = days / 7;
    if days < 30 {
        return match lang {
            Language::En => format!("{weeks}w ago"),
            Language::PtBr => format!("Há {weeks} sem"),
        };
    }
    let months = days / 30;
    if months < 12 {
        return match lang {
            Language::En => format!("{months}mo ago"),
            Language::PtBr => {
                if months == 1 {
                    "Há 1 mês".to_string()
                } else {
                    format!("Há {months} meses")
                }
            }
        };
    }
    let years = days / 365;
    match lang {
        Language::En => format!("{years}y ago"),
        Language::PtBr => {
            if years == 1 {
                "Há 1 ano".to_string()
            } else {
                format!("Há {years} anos")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requer ffmpeg e ffprobe; verifica arquivos FLAC com tags reais"]
    fn metadata_fixture_orders_files_and_invalidates_cache() {
        let dir = std::env::temp_dir().join(format!(
            "vinyl-order-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let make = |name: &str, disc: &str, track: &str| {
            let path = dir.join(name);
            let result = std::process::Command::new("ffmpeg")
                .args([
                    "-v",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "anullsrc=r=8000:cl=mono",
                    "-t",
                    "0.02",
                    "-c:a",
                    "flac",
                    "-metadata",
                ])
                .arg(format!("disc={disc}"))
                .arg("-metadata")
                .arg(format!("track={track}"))
                .arg(&path)
                .status()
                .unwrap();
            assert!(result.success());
            path
        };
        let disc2 = make("01-wrong.flac", "2/2", "1/3");
        let first = make("20-first.flac", "1/2", "1/3");
        let second = make("02-second.flac", "1/2", "2/3");
        let groups = ordered_albums(vec![disc2.clone(), second.clone(), first.clone()]);
        assert_eq!(groups[&dir], [first.clone(), second, disc2]);
        assert_eq!(
            read_order(&first),
            TrackTags {
                disc: Some(1),
                track: Some(1),
                album: None,
                artist: None,
                year: None,
                ..Default::default()
            }
        );
        make("20-first.flac", "2/2", "3/3");
        assert_eq!(
            read_order(&first),
            TrackTags {
                disc: Some(2),
                track: Some(3),
                album: None,
                artist: None,
                year: None,
                ..Default::default()
            }
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn parses_totals_aliases_and_ignores_invalid_numbers() {
        assert_eq!(
            parse_tags("TAG:DISCNUMBER=2/3\nTAG:TRACKNUMBER=10/12"),
            TrackTags {
                disc: Some(2),
                track: Some(10),
                album: None,
                artist: None,
                year: None,
                ..Default::default()
            }
        );
        assert_eq!(
            parse_tags("TAG:disc=0\nTAG:track=invalid\nTAG:TRACKNUMBER=03/09"),
            TrackTags {
                disc: None,
                track: Some(3),
                album: None,
                artist: None,
                year: None,
                ..Default::default()
            }
        );
        assert_eq!(number("-1"), None);
        assert_eq!(number("1x"), None);
    }

    #[test]
    fn parses_rich_tags_album_artist_year() {
        let text = "TAG:ALBUM=Wish You Were Here\nTAG:ARTIST=Pink Floyd\nTAG:DATE=1975-09-12\nTAG:track=2/5";
        let parsed = parse_tags(text);
        assert_eq!(
            parsed,
            TrackTags {
                disc: None,
                track: Some(2),
                album: Some("Wish You Were Here".to_string()),
                artist: Some("Pink Floyd".to_string()),
                performer: Some("Pink Floyd".to_string()),
                year: Some(1975),
                ..Default::default()
            }
        );
    }

    #[test]
    fn parses_various_year_formats() {
        assert_eq!(parse_year("1975-09-12"), Some(1975));
        assert_eq!(parse_year("2016"), Some(2016));
        assert_eq!(parse_year("2001/01/01"), Some(2001));
        assert_eq!(parse_year("Ano 1994"), Some(1994));
        assert_eq!(parse_year(""), None);
        assert_eq!(parse_year("abc"), None);
        assert_eq!(parse_year("999"), None);
        assert_eq!(parse_year("3001"), None);
    }

    #[test]
    fn album_sort_modes_work_deterministically() {
        let make_album =
            |name: &str, artist: &str, year: Option<u32>, folder: &str| AlbumMetadata {
                folder: PathBuf::from(folder),
                title: name.to_string(),
                artist: artist.to_string(),
                year,
                tracks: Vec::new(),
            };

        let a = make_album(
            "Wish You Were Here",
            "Pink Floyd",
            Some(1975),
            "/music/pink-floyd/wish",
        );
        let b = make_album(
            "Savage Mode",
            "21 Savage",
            Some(2016),
            "/music/21-savage/savage",
        );
        let c = make_album("Abba Gold", "ABBA", Some(1992), "/music/abba/gold");
        let d = make_album("Unknown Album", "Z-Artist", None, "/music/z/unknown");

        let mut list = vec![a.clone(), b.clone(), c.clone(), d.clone()];

        // TitleAsc
        sort_albums(&mut list, AlbumSortMode::TitleAsc);
        assert_eq!(list[0].title, "Abba Gold");
        assert_eq!(list[1].title, "Savage Mode");
        assert_eq!(list[2].title, "Unknown Album");
        assert_eq!(list[3].title, "Wish You Were Here");

        // TitleDesc
        sort_albums(&mut list, AlbumSortMode::TitleDesc);
        assert_eq!(list[0].title, "Wish You Were Here");
        assert_eq!(list[3].title, "Abba Gold");

        // ArtistAsc
        sort_albums(&mut list, AlbumSortMode::ArtistAsc);
        assert_eq!(list[0].artist, "21 Savage");
        assert_eq!(list[1].artist, "ABBA");
        assert_eq!(list[2].artist, "Pink Floyd");
        assert_eq!(list[3].artist, "Z-Artist");

        // YearDesc (mais recentes primeiro, None no fim)
        sort_albums(&mut list, AlbumSortMode::YearDesc);
        assert_eq!(list[0].year, Some(2016));
        assert_eq!(list[1].year, Some(1992));
        assert_eq!(list[2].year, Some(1975));
        assert_eq!(list[3].year, None);

        // YearAsc (mais antigos primeiro, None no fim)
        sort_albums(&mut list, AlbumSortMode::YearAsc);
        assert_eq!(list[0].year, Some(1975));
        assert_eq!(list[1].year, Some(1992));
        assert_eq!(list[2].year, Some(2016));
        assert_eq!(list[3].year, None);
    }

    #[test]
    fn metadata_overrides_names_and_handles_multiple_discs() {
        let paths: Vec<_> = [
            "01-wrong.flac",
            "20-first.flac",
            "02-second.flac",
            "10-no-tags.flac",
            "2-no-tags.flac",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        let (sorted, _) = order_tracks(paths, |p| match p.to_str().unwrap() {
            "01-wrong.flac" => TrackTags {
                disc: Some(2),
                track: Some(1),
                ..Default::default()
            },
            "20-first.flac" => TrackTags {
                disc: Some(1),
                track: Some(1),
                ..Default::default()
            },
            "02-second.flac" => TrackTags {
                disc: None,
                track: Some(2),
                ..Default::default()
            },
            _ => TrackTags::default(),
        });
        assert_eq!(
            sorted,
            [
                "20-first.flac",
                "02-second.flac",
                "2-no-tags.flac",
                "10-no-tags.flac",
                "01-wrong.flac"
            ]
            .map(PathBuf::from)
        );
    }

    #[test]
    fn natural_order_is_numeric_and_deterministic_on_ties() {
        assert_eq!(natural_cmp("2.flac", "10.flac"), Ordering::Less);
        assert_eq!(natural_cmp("0002.flac", "2.flac"), Ordering::Equal);
        assert_eq!(
            natural_cmp("9999999999999999999999", "10000000000000000000000"),
            Ordering::Less
        );
        let a: Vec<_> = ["02.flac", "2.flac"].iter().map(PathBuf::from).collect();
        let mut b = a.clone();
        b.reverse();
        let (sorted_a, _) = order_tracks(a, |_| TrackTags::default());
        let (sorted_b, _) = order_tracks(b, |_| TrackTags::default());
        assert_eq!(sorted_a, sorted_b);
    }

    #[test]
    fn parses_dj_tags_genre_bpm_and_key() {
        let text = "TAG:GENRE=Progressive Rock\nTAG:TBPM=124.6 BPM\nTAG:INITIALKEY=8A";
        let parsed = parse_tags(text);
        assert_eq!(parsed.genre.as_deref(), Some("Progressive Rock"));
        assert_eq!(parsed.bpm, Some(125));
        assert_eq!(parsed.initial_key.as_deref(), Some("8A"));
        assert_eq!(parse_bpm_value("92,4"), Some(92));
        assert_eq!(parse_bpm_value("999"), None);
    }

    #[test]
    fn recent_catalog_orders_by_timestamp_and_caps_limits() {
        let p_old_1 = PathBuf::from("/tmp/recent_test/OldAlbum/01.flac");
        let p_old_2 = PathBuf::from("/tmp/recent_test/OldAlbum/02.flac");
        let p_mid = PathBuf::from("/tmp/recent_test/MidAlbum/01.flac");
        let p_new_a = PathBuf::from("/tmp/recent_test/NewAlbum/01.flac");
        let p_new_b = PathBuf::from("/tmp/recent_test/NewAlbum/02.flac");

        let catalog = build_recent_catalog_with_timestamps(
            vec![
                p_old_1.clone(),
                p_old_2.clone(),
                p_mid.clone(),
                p_new_a.clone(),
                p_new_b.clone(),
            ],
            |p| match p.to_str() {
                Some(s) if s.ends_with("NewAlbum/02.flac") => 5_000,
                Some(s) if s.ends_with("NewAlbum/01.flac") => 4_000,
                Some(s) if s.ends_with("MidAlbum/01.flac") => 3_000,
                Some(s) if s.ends_with("OldAlbum/02.flac") => 2_000,
                _ => 1_000,
            },
            2,
            4,
        );

        assert_eq!(catalog.albums.len(), 2);
        assert_eq!(catalog.albums[0].album.title, "NewAlbum");
        assert_eq!(catalog.albums[0].added_secs, 5_000);
        assert_eq!(catalog.albums[1].album.title, "MidAlbum");
        assert_eq!(catalog.albums[1].added_secs, 3_000);

        assert_eq!(catalog.tracks.len(), 4);
        let track_paths: Vec<PathBuf> = catalog.tracks.into_iter().map(|t| t.path).collect();
        assert_eq!(track_paths, vec![p_new_b, p_new_a, p_mid, p_old_2]);
    }

    #[test]
    fn file_added_timestamp_reads_real_file_mtime() {
        let dir = std::env::temp_dir().join(format!(
            "vinylplayer_ts_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("track.flac");
        let file = std::fs::File::create(&file_path).unwrap();
        file.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000))
            .unwrap();
        let ts = file_added_timestamp_secs(&file_path);
        assert!(ts >= 1_700_000_000);
        assert_eq!(file_added_timestamp_secs(&dir.join("missing.flac")), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn formats_relative_added_time_en_and_pt_br() {
        let now = 10_000_000_u64;
        assert_eq!(format_relative_added(0, now, Language::En), "");
        assert_eq!(
            format_relative_added(now - 20, now, Language::En),
            "Just now"
        );
        assert_eq!(
            format_relative_added(now - 20, now, Language::PtBr),
            "Agora"
        );
        assert_eq!(
            format_relative_added(now - 15 * 60, now, Language::PtBr),
            "Há 15 min"
        );
        assert_eq!(
            format_relative_added(now - 3 * 3600, now, Language::En),
            "3h ago"
        );
        assert_eq!(
            format_relative_added(now - 86_400, now, Language::PtBr),
            "Ontem"
        );
        assert_eq!(
            format_relative_added(now - 4 * 86_400, now, Language::En),
            "4d ago"
        );
        assert_eq!(
            format_relative_added(now - 14 * 86_400, now, Language::PtBr),
            "Há 2 sem"
        );
        assert_eq!(
            format_relative_added(now - 65 * 86_400, now, Language::PtBr),
            "Há 2 meses"
        );
    }
}
