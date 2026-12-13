//! Caratteri retrò inclusi nel programma (Google Fonts, licenze OFL / Apache 2.0).

use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};
use ttf_parser::Face;

pub struct FontInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub era: &'static str,
    pub data: &'static [u8],
}

macro_rules! font {
    ($id:expr, $name:expr, $era:expr, $file:expr) => {
        FontInfo {
            id: $id,
            name: $name,
            era: $era,
            data: include_bytes!(concat!("../assets/fonts/", $file)),
        }
    };
}

pub static FONTS: &[FontInfo] = &[
    font!("bebas", "Bebas Neue", "Classico", "BebasNeue-Regular.ttf"),
    font!("shrikhand", "Shrikhand", "Anni 70", "Shrikhand-Regular.ttf"),
    font!("righteous", "Righteous", "Anni 70", "Righteous-Regular.ttf"),
    font!("pacifico", "Pacifico", "Anni 70", "Pacifico-Regular.ttf"),
    font!("monoton", "Monoton", "Anni 80", "Monoton-Regular.ttf"),
    font!("audiowide", "Audiowide", "Anni 80", "Audiowide-Regular.ttf"),
    font!("pressstart", "Press Start 2P", "Anni 80", "PressStart2P-Regular.ttf"),
    font!("bungee", "Bungee", "Anni 80", "Bungee-Regular.ttf"),
    font!("vt323", "VT323", "Anni 90", "VT323-Regular.ttf"),
    font!("bangers", "Bangers", "Anni 90", "Bangers-Regular.ttf"),
    font!("marker", "Permanent Marker", "Anni 90", "PermanentMarker-Regular.ttf"),
    font!("elite", "Special Elite", "Anni 90", "SpecialElite-Regular.ttf"),
    font!("anton", "Anton", "Anni 80", "Anton-Regular.ttf"),
    font!("fjalla", "Fjalla One", "Anni 80", "FjallaOne-Regular.ttf"),
    font!("archivo", "Archivo Black", "Anni 80", "ArchivoBlack-Regular.ttf"),
    font!("passion", "Passion One", "Anni 80", "PassionOne-Regular.ttf"),
    font!("squada", "Squada One", "Anni 80", "SquadaOne-Regular.ttf"),
    font!("russo", "Russo One", "Anni 80", "RussoOne-Regular.ttf"),
    font!("rubikmono", "Rubik Mono One", "Anni 80", "RubikMonoOne-Regular.ttf"),
    font!("alfaslab", "Alfa Slab One", "Anni 70", "AlfaSlabOne-Regular.ttf"),
    font!("ultra", "Ultra", "Anni 70", "Ultra-Regular.ttf"),
    font!("titan", "Titan One", "Anni 70", "TitanOne-Regular.ttf"),
    font!("lobster", "Lobster", "Anni 70", "Lobster-Regular.ttf"),
    font!("bowlby", "Bowlby One SC", "Anni 70", "BowlbyOneSC-Regular.ttf"),
];

static FACES: OnceLock<Vec<Face<'static>>> = OnceLock::new();

/// Carattere per cinese e giapponese (Noto Sans SC, OFL): per l'interfaccia e per i nomi
/// scritti in questi alfabeti sulle etichette.
pub static CJK: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-VF.ttf");

/// I caratteri inclusi: quelli di FONTS, poi quello cinese/giapponese.
fn builtin_faces() -> &'static [Face<'static>] {
    FACES.get_or_init(|| {
        let mut v: Vec<Face<'static>> = FONTS
            .iter()
            .map(|f| Face::parse(f.data, 0).expect("carattere incluso non valido"))
            .collect();
        let mut cjk = Face::parse(CJK, 0).expect("carattere CJK non valido");
        // carattere variabile: le etichette lo usano in grassetto
        cjk.set_variation(ttf_parser::Tag::from_bytes(b"wght"), 700.0);
        v.push(cjk);
        v
    })
}

// ---------------------------------------------------------------- caratteri caricati dall'utente

/// Un carattere scelto dall'utente con "Carica carattere…" (es. Bell Bottom Laser).
/// Non è incluso nel programma: il file viene copiato nella cartella dei dati dell'app.
pub struct CustomFont {
    /// "file:<nome del file>", salvato nelle etichette.
    pub id: String,
    pub name: String,
    pub face: Face<'static>,
}

pub const CUSTOM_ERA: &str = "Personale";

static CUSTOM: RwLock<Vec<&'static CustomFont>> = RwLock::new(Vec::new());

fn customs() -> Vec<&'static CustomFont> {
    CUSTOM.read().map(|v| v.clone()).unwrap_or_default()
}

/// Indice del primo carattere caricato: dopo quelli inclusi e quello cinese/giapponese.
fn custom_base() -> usize {
    FONTS.len() + 1
}

/// Il carattere numero `i`: incluso, cinese/giapponese o caricato (il primo, se non c'è più).
pub fn face(i: usize) -> &'static Face<'static> {
    let builtin = builtin_faces();
    if i < builtin.len() {
        return &builtin[i];
    }
    match customs().get(i - custom_base()) {
        Some(c) => &c.face,
        None => &builtin[0],
    }
}

/// Un carattere da mostrare nelle schede: id, nome, epoca e indice.
pub struct Choice {
    pub id: String,
    pub name: String,
    pub era: &'static str,
    pub index: usize,
}

/// Tutti i caratteri da scegliere: quelli inclusi, poi quelli caricati.
pub fn choices() -> Vec<Choice> {
    let mut v: Vec<Choice> = FONTS
        .iter()
        .enumerate()
        .map(|(i, f)| Choice { id: f.id.into(), name: f.name.into(), era: f.era, index: i })
        .collect();
    for (k, c) in customs().iter().enumerate() {
        v.push(Choice { id: c.id.clone(), name: c.name.clone(), era: CUSTOM_ERA, index: custom_base() + k });
    }
    v
}

pub fn index_of(id: &str) -> usize {
    if let Some(i) = FONTS.iter().position(|f| f.id == id) {
        return i;
    }
    customs().iter().position(|c| c.id == id).map(|k| custom_base() + k).unwrap_or(0)
}

pub fn name_of(i: usize) -> String {
    if i < FONTS.len() {
        return FONTS[i].name.into();
    }
    customs().get(i.wrapping_sub(custom_base())).map(|c| c.name.clone()).unwrap_or_else(|| FONTS[0].name.into())
}

/// La cartella dove vengono tenuti i caratteri caricati.
pub fn custom_dir() -> Option<PathBuf> {
    eframe::storage_dir("Etichette Jukebox").map(|d| d.join("fonts"))
}

/// Il nome del carattere scritto nel file (famiglia), altrimenti il nome del file.
fn family_name(face: &Face, fallback: &str) -> String {
    let names = face.names();
    for id in [ttf_parser::name_id::TYPOGRAPHIC_FAMILY, ttf_parser::name_id::FAMILY, ttf_parser::name_id::FULL_NAME] {
        for n in names.into_iter().filter(|n| n.name_id == id) {
            if let Some(s) = n.to_string() {
                if !s.trim().is_empty() {
                    return s.trim().to_string();
                }
            }
            // vecchi caratteri con il nome solo in codifica Macintosh Roman
            if n.platform_id == ttf_parser::PlatformId::Macintosh && n.name.is_ascii() && !n.name.is_empty() {
                return String::from_utf8_lossy(n.name).trim().to_string();
            }
        }
    }
    fallback.to_string()
}

/// Registra un carattere dai suoi byte; restituisce il suo id. Se c'è già, non lo duplica.
fn register(file_name: &str, bytes: Vec<u8>) -> Result<String, String> {
    let id = format!("file:{file_name}");
    if customs().iter().any(|c| c.id == id) {
        return Ok(id);
    }
    // il carattere resta in memoria finché il programma è aperto
    let data: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    let face = Face::parse(data, 0).map_err(|e| format!("{e}"))?;
    let stem = std::path::Path::new(file_name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let name = family_name(&face, &stem);
    let font: &'static CustomFont = Box::leak(Box::new(CustomFont { id: id.clone(), name, face }));
    if let Ok(mut v) = CUSTOM.write() {
        v.push(font);
    }
    Ok(id)
}

/// Carica un file .ttf/.otf, lo copia nella cartella dei caratteri e lo aggiunge alla scelta.
/// Con `keep` falso (prove e foto di controllo) il file non viene copiato.
pub fn load_custom(path: &std::path::Path, keep: bool) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let file_name = path.file_name().map(|f| f.to_string_lossy().to_string()).ok_or("nome del file mancante")?;
    // prima di copiarlo controlla che sia davvero un carattere
    Face::parse(&bytes, 0).map_err(|e| format!("{e}"))?;
    if let Some(dir) = custom_dir().filter(|_| keep) {
        let _ = std::fs::create_dir_all(&dir);
        let dest = dir.join(&file_name);
        if !dest.exists() {
            let _ = std::fs::write(&dest, &bytes);
        }
    }
    register(&file_name, bytes)
}

/// All'avvio: rilegge i caratteri caricati le volte precedenti.
pub fn load_saved() {
    let Some(dir) = custom_dir() else { return };
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    files.sort();
    for p in files {
        let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if ext == "ttf" || ext == "otf" {
            if let (Ok(bytes), Some(name)) = (std::fs::read(&p), p.file_name()) {
                let _ = register(&name.to_string_lossy(), bytes);
            }
        }
    }
}

/// Toglie un carattere caricato (e il suo file nella cartella dei dati).
pub fn remove_custom(id: &str) {
    if let Ok(mut v) = CUSTOM.write() {
        v.retain(|c| c.id != id);
    }
    if let (Some(dir), Some(file)) = (custom_dir(), id.strip_prefix("file:")) {
        let _ = std::fs::remove_file(dir.join(file));
    }
}

/// Font usati quando un carattere non contiene una lettera (accenti rari, cinese, giapponese).
pub fn fallbacks() -> [usize; 3] {
    [2, 0, FONTS.len()]
}
