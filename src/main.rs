#![windows_subsystem = "windows"]

use directories::ProjectDirs;
use eframe::{egui, NativeOptions};
use eframe::egui::RichText;
use egui::{Color32, Frame, ScrollArea, Stroke, TextEdit, Vec2};
use ring::rand::SecureRandom;
use ring::{aead, pbkdf2, rand};
use rusqlite::{params, Connection, Result};
use std::num::NonZeroU32;

#[derive(Default)]
struct ImportPopupState {
    open: bool,
    journals: Vec<String>,
    selected_journal: Option<usize>,
    password: String,
    error: Option<String>,
    creating_new: bool,
    new_journal_name: String,
    pending_deletion: Option<usize>,
}

// --- AJOUTS DÉBUT ---
// Constantes pour le chiffrement
const SALT: &[u8] = b"un_salt_fixe_mais_long_et_secret";
const ITERATIONS: u32 = 100_000;
const KEY_LEN: usize = 32;

// Structure pour la base de données
struct Database {
    conn: Connection,
}


// Fonctions de chiffrement
fn derive_key(password: &str) -> [u8; KEY_LEN] {
    let mut key = [0u8; KEY_LEN];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(ITERATIONS).unwrap(),
        SALT,
        password.as_bytes(),
        &mut key,
    );
    key
}

fn encrypt_data(key: &[u8], data: &str) -> Result<Vec<u8>, ring::error::Unspecified> {
    let rng = rand::SystemRandom::new();
    let mut nonce = [0u8; 12];
    rng.fill(&mut nonce)?;

    let mut in_out = data.as_bytes().to_vec();
    let sealing_key = aead::LessSafeKey::new(
        aead::UnboundKey::new(&aead::AES_256_GCM, key)?
    );

    sealing_key.seal_in_place_append_tag(
        aead::Nonce::assume_unique_for_key(nonce),
        aead::Aad::empty(),
        &mut in_out,
    )?;

    let mut result = nonce.to_vec();
    result.extend_from_slice(&in_out);
    Ok(result)
}

fn decrypt_data(key: &[u8], data: &[u8]) -> Result<String, ring::error::Unspecified> {
    if data.len() < 12 {
        return Err(ring::error::Unspecified);
    }

    let nonce = &data[0..12];
    let ciphertext = &data[12..];

    let opening_key = aead::LessSafeKey::new(
        aead::UnboundKey::new(&aead::AES_256_GCM, key)?
    );

    let mut in_out = ciphertext.to_vec();
    let decrypted_data = opening_key.open_in_place(
        aead::Nonce::try_assume_unique_for_key(nonce).unwrap(),
        aead::Aad::empty(),
        &mut in_out,
    )?;

    String::from_utf8(decrypted_data.to_vec())
        .map_err(|_| ring::error::Unspecified)
}

impl Database {
    fn new(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS entries (
                id INTEGER PRIMARY KEY,
                title BLOB NOT NULL,
                content BLOB NOT NULL,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;
        Ok(Database { conn })
    }

    fn save_entry(&self, title: &[u8], content: &[u8]) -> Result<()> {
        self.conn.execute(
            "INSERT INTO entries (title, content) VALUES (?, ?)",
            params![title, content],
        )?;
        Ok(())
    }

    fn load_last_entry(&self) -> Result<(Vec<u8>, Vec<u8>)> {
        let mut stmt = self.conn.prepare(
            "SELECT title, content FROM entries ORDER BY id DESC LIMIT 1"
        )?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            let title: Vec<u8> = row.get(0)?;
            let content: Vec<u8> = row.get(1)?;
            Ok((title, content))
        } else {
            Err(rusqlite::Error::QueryReturnedNoRows)
        }
    }
}
// --- AJOUTS FIN ---

struct JournalIntimer {
    title: String,
    password: String,
    main: String,
    // --- AJOUTS DÉBUT ---
    db: Option<Database>,
    error: Option<String>,
    db_path: String,
    import_popup: ImportPopupState,
    // --- AJOUTS FIN ---
}

// --- AJOUTS DÉBUT ---
impl JournalIntimer {

    fn init_db_if_none(&mut self) -> Result<(), String> {
        if self.db.is_none() {
            match Database::new(&self.db_path) {
                Ok(db) => {
                    self.db = Some(db);
                    Ok(())
                }
                Err(e) => Err(format!("Erreur DB: {}", e)),
            }
        } else {
            Ok(())
        }
    }
    fn save_to_db(&mut self) {
        if let Err(e) = self.init_db_if_none() {
            self.error = Some(e);
            return;
        }

        if let Some(db) = &self.db {
            let key = derive_key(&self.password);
            match encrypt_data(&key, &self.title) {
                Ok(enc_title) => {
                    match encrypt_data(&key, &self.main) {
                        Ok(enc_content) => {
                            if let Err(e) = db.save_entry(&enc_title, &enc_content) {
                                self.error = Some(format!("Erreur de sauvegarde: {}", e));
                            } else {
                                self.error = None;
                            }
                        }
                        Err(_) => self.error = Some("Erreur de chiffrement du contenu".into()),
                    }
                }
                Err(_) => self.error = Some("Erreur de chiffrement du titre".into()),
            }
        }
    }


    fn load_from_db(&mut self) {
        if let Err(e) = self.init_db_if_none() {
            self.error = Some(e);
            return;
        }

        if let Some(db) = &self.db {
            let key = derive_key(&self.password);
            match db.load_last_entry() {
                Ok((enc_title, enc_content)) => {
                    match decrypt_data(&key, &enc_title) {
                        Ok(title) => {
                            match decrypt_data(&key, &enc_content) {
                                Ok(content) => {
                                    self.title = title;
                                    self.main = content;
                                    self.error = None;
                                }
                                Err(_) => self.error = Some("Erreur de déchiffrement du contenu".into()),
                            }
                        }
                        Err(_) => self.error = Some("Erreur de déchiffrement du titre".into()),
                    }
                }
                Err(e) => self.error = Some(format!("Erreur de chargement: {}", e)),
            }
        }
    }

    fn clear_fields(&mut self) {
        self.title.clear();
        self.main.clear();
        self.password.clear();
        self.error = None;
        self.close_current_journal();
    }

    fn open_import_popup(&mut self) {
        self.import_popup.open = true;
        self.import_popup.error = None;
        self.import_popup.password.clear();
        self.import_popup.selected_journal = None;
        self.import_popup.creating_new = false;
        self.import_popup.new_journal_name.clear();
        self.import_popup.pending_deletion = None;

        // Recherche des journaux dans AppData/Journals
        self.import_popup.journals.clear();
        if let Some(data_dir) = Self::get_appdata_journals_dir() {
            if let Ok(entries) = std::fs::read_dir(data_dir) {
                for entry in entries.flatten() {
                    if let Ok(file_type) = entry.file_type() {
                        if file_type.is_file() {
                            if let Some(file_name) = entry.file_name().to_str() {
                                if file_name.ends_with(".db") {
                                    let journal_name = file_name.trim_end_matches(".db").to_string();
                                    self.import_popup.journals.push(journal_name);
                                }
                            }
                        }
                    }
                }
            }
        }

        self.import_popup.journals.sort();
    }



    fn get_appdata_db_path(name: &str) -> String {
        if let Some(proj_dirs) = ProjectDirs::from("com", "TrouveMe", "JournalIntime") {
            let data_dir = proj_dirs.data_dir().join("Journals");
            if let Err(e) = std::fs::create_dir_all(&data_dir) {
                eprintln!("Erreur de création du dossier AppData: {e}");
            }
            data_dir.join(format!("{}.db", name)).to_string_lossy().into_owned()
        } else {
            format!("{}.db", name)
        }
    }

    fn get_appdata_journals_dir() -> Option<std::path::PathBuf> {
        ProjectDirs::from("com", "TrouveMe", "JournalIntime").map(|proj_dirs| {
            let dir = proj_dirs.data_dir().join("Journals");
            if let Err(e) = std::fs::create_dir_all(&dir) {
                eprintln!("Erreur de création du dossier Journals: {e}");
            }
            dir
        })
    }



    fn try_import_journal(&mut self) {
        if self.import_popup.creating_new {
            // Création d'un nouveau journal
            let new_name = self.import_popup.new_journal_name.trim();
            if new_name.is_empty() {
                self.import_popup.error = Some("Le nom du journal ne peut pas être vide".to_string());
                return;
            }

            let db_path = Self::get_appdata_db_path(new_name);
            match Database::new(&db_path) {
                Ok(db) => {
                    self.db = Some(db);
                    self.db_path = db_path;
                    self.import_popup.open = false;
                    self.error = None;
                    self.title.clear();
                    self.main.clear();
                    self.password = self.import_popup.password.clone();
                }
                Err(e) => {
                    self.import_popup.error = Some(format!("Erreur de création: {}", e));
                }
            }
        } else if let Some(index) = self.import_popup.selected_journal {
            // Ouverture d'un journal existant
            let journal_name = &self.import_popup.journals[index];
            let db_path = Self::get_appdata_db_path(journal_name);

            match Database::new(&db_path) {
                Ok(db) => {
                    let key = derive_key(&self.import_popup.password);

                    // Vérification du mot de passe
                    if let Ok((enc_title, _)) = db.load_last_entry() {
                        if decrypt_data(&key, &enc_title).is_ok() {
                            self.db = Some(db);
                            self.db_path = db_path;
                            self.import_popup.open = false;
                            self.error = None;
                            self.password = self.import_popup.password.clone();
                            self.load_from_db();
                            return;
                        }
                    }
                    self.import_popup.error = Some("Mot de passe incorrect".to_string());
                }
                Err(e) => {
                    self.import_popup.error = Some(format!("Erreur d'ouverture: {}", e));
                }
            }
        } else {
            self.import_popup.error = Some("Veuillez sélectionner un journal".to_string());
        }
    }
    fn delete_selected_journal(&mut self) {
        if let Some(index) = self.import_popup.pending_deletion {
            if let Some(journal_name) = self.import_popup.journals.get(index) {
                let db_path = Self::get_appdata_db_path(journal_name);

                // Supprimer le fichier de la base de données
                if let Err(e) = std::fs::remove_file(&db_path) {
                    self.import_popup.error = Some(format!("Erreur de suppression: {}", e));
                } else {
                    // Mettre à jour la liste des journaux
                    self.import_popup.journals.remove(index);
                    self.import_popup.selected_journal = None;
                    self.import_popup.pending_deletion = None;
                }
            }
        }
    }
    // Nouvelle méthode pour fermer le journal courant
    fn close_current_journal(&mut self) {
        self.db = None; // Fermer la connexion à la base
        self.title.clear();
        self.password.clear();
        self.main.clear();
        self.error = None;
        self.db_path = "".to_string(); // Réinitialiser le chemin
    }
}
// --- AJOUTS FIN ---

impl eframe::App for JournalIntimer {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Popup d'importation de journal
        if self.import_popup.open {
            egui::Window::new("Gestion des Journaux")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    Frame::new()
                        .inner_margin(egui::vec2(10.0, 10.0))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                if self.import_popup.creating_new {
                                    ui.heading("Créer un nouveau journal");
                                    ui.add_space(10.0);

                                    // Nom du nouveau journal
                                    ui.horizontal(|ui| {
                                        ui.label("Nom:");
                                        ui.add(
                                            TextEdit::singleline(&mut self.import_popup.new_journal_name)
                                                .desired_width(200.0)
                                        );
                                    });
                                } else {
                                    ui.heading("Sélectionnez un journal à importer");
                                    ui.add_space(10.0);

                                    // Liste des journaux
                                    ScrollArea::vertical()
                                        .max_height(200.0)
                                        .show(ui, |ui| {
                                            for (i, journal) in self.import_popup.journals.iter().enumerate() {
                                                let selected = self.import_popup.selected_journal == Some(i);
                                                if ui.selectable_label(selected, journal).clicked() {
                                                    self.import_popup.selected_journal = Some(i);
                                                }
                                            }
                                        });
                                }
                            });
                            ui.add_space(15.0);

                            // Champ de mot de passe
                            ui.horizontal(|ui| {
                                ui.label("Mot de passe:");
                                ui.add(
                                    TextEdit::singleline(&mut self.import_popup.password)
                                        .password(true)
                                        .desired_width(150.0)
                                );
                            });

                            ui.add_space(10.0);

                            // Boutons
                            ui.horizontal(|ui| {
                                if ui.button("Annuler").clicked() {
                                    self.import_popup.open = false;
                                }

                                if self.import_popup.creating_new {
                                    if ui.button("Créer").clicked() {
                                        self.try_import_journal();
                                    }
                                } else {
                                    if ui.button("Ouvrir").clicked() {
                                        self.try_import_journal();
                                    }

                                    if ui.button("Nouveau Journal").clicked() {
                                        self.import_popup.creating_new = true;
                                        self.import_popup.selected_journal = None;
                                    }

                                    // --- AJOUT DÉBUT : Bouton Supprimer ---
                                    if let Some(selected) = self.import_popup.selected_journal {
                                        if self.import_popup.pending_deletion != Some(selected) {
                                            if ui.button("Supprimer")
                                                .on_hover_text("Supprimer le journal sélectionné")
                                                .clicked()
                                            {
                                                self.import_popup.pending_deletion = Some(selected);
                                            }
                                        } else {
                                            // Mode confirmation de suppression
                                            ui.horizontal(|ui| {
                                                ui.label("Confirmer?");
                                                if ui.button("✅ Oui").clicked() {
                                                    self.delete_selected_journal();
                                                }
                                                if ui.button("❌ Non").clicked() {
                                                    self.import_popup.pending_deletion = None;
                                                }
                                            });
                                        }
                                    }
                                    // --- AJOUT FIN ---
                                }
                            });

                            // Affichage des erreurs
                            if let Some(err) = &self.import_popup.error {
                                ui.add_space(10.0);
                                ui.label(RichText::new(err).color(Color32::RED));
                            }
                        });
                });
        }

        egui::CentralPanel::default()
            .frame(Frame::new().fill(Color32::from_rgb(245, 248, 255)))
            .show(ctx, |ui| {
                let win_width = ctx.available_rect().width();
                let base_size = 50.0;
                let relative_size = base_size * (win_width / 800.0);

                ui.vertical_centered(|ui| {
                    ui.add_space(20.0);
                    ui.label(
                        RichText::new("📝 Journal Intime")
                            .size(relative_size)
                            .color(Color32::from_rgb(44, 62, 80))
                            .strong(),
                    );
                    ui.add_space(30.0);

                    // Titre
                    let group_size = Vec2::new(win_width * 0.7, 40.0);
                    let (rect, _response) = ui.allocate_exact_size(group_size, egui::Sense::hover());
                    let mut group_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .layout(*ui.layout())
                            .max_rect(rect)
                            .ui_stack_info(egui::UiStackInfo::default()),
                    );
                    ui.add_space(35.0);

                    Frame::new()
                        .stroke(Stroke::new(1.5, Color32::from_rgb(200, 220, 255)))
                        .corner_radius(16.0)
                        .inner_margin(egui::vec2(12.0, 8.0))
                        .outer_margin(egui::vec2(0.0, 18.0))
                        .fill(Color32::from_rgb(255, 255, 255))
                        .show(&mut group_ui, |ui| {
                            let width = group_size.x;
                            let title_response = ui.add(
                                TextEdit::singleline(&mut self.title)
                                    .text_color(Color32::BLACK)
                                    .desired_width(width)
                                    .frame(false)
                                    .font(egui::FontId::new(16.0, egui::FontFamily::Proportional)),
                            );

                            if self.title.is_empty() && !title_response.has_focus() {
                                let rect = title_response.rect;
                                let pos = egui::pos2(rect.left(), rect.center().y);
                                ui.painter().text(
                                    pos,
                                    egui::Align2::LEFT_CENTER,
                                    "Titre de votre Journal...",
                                    egui::FontId::default(),
                                    Color32::from_rgb(180, 180, 200),
                                );
                            }
                        });
                    // Mot de passe
                    let password_size = Vec2::new(win_width * 0.5, 40.0);
                    let (rect, _response) = ui.allocate_exact_size(password_size, egui::Sense::hover());
                    let mut group_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .layout(*ui.layout())
                            .max_rect(rect)
                            .ui_stack_info(egui::UiStackInfo::default()),
                    );
                    Frame::new()
                        .stroke(Stroke::new(1.2, Color32::from_rgb(200, 220, 255)))
                        .corner_radius(16)
                        .inner_margin(egui::vec2(12.0, 8.0))
                        .outer_margin(egui::vec2(0.0, -5.0))
                        .fill(Color32::from_rgb(250, 252, 255))
                        .show(&mut group_ui, |ui| {
                            let width = password_size.x;
                            let password_response = ui.add(
                                TextEdit::singleline(&mut self.password)
                                    .password(true)
                                    .text_color(Color32::BLACK)
                                    .font(egui::FontId::new(14.0, egui::FontFamily::Proportional))
                                    .desired_width(width)
                                    .frame(false),
                            );

                            if self.password.is_empty() && !password_response.has_focus() {
                                let rect = password_response.rect;
                                let pos = egui::pos2(rect.left(), rect.center().y);
                                ui.painter().text(
                                    pos,
                                    egui::Align2::LEFT_CENTER,
                                    "Mots de Passe...",
                                    egui::FontId::default(),
                                    Color32::GRAY,
                                );
                            }
                        });
                    // Contenu principal
                    let main_size = Vec2::new(win_width * 0.9, 300.0);
                    let (rect, _response) = ui.allocate_exact_size(main_size, egui::Sense::hover());
                    let mut group_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .layout(*ui.layout())
                            .max_rect(rect)
                            .ui_stack_info(egui::UiStackInfo::default()),
                    );

                    Frame::new()
                        .stroke(Stroke::new(2.0, Color32::from_rgb(200, 220, 255)))
                        .fill(Color32::from_rgb(255, 255, 255))
                        .corner_radius(18)
                        .inner_margin(egui::vec2(14.0, 12.0))
                        .outer_margin(egui::vec2(0.0, 30.0))
                        .show(&mut group_ui, |ui| {
                            let width = main_size.x;
                            ScrollArea::vertical()
                                .auto_shrink([false; 2])
                                .max_height(300.0)
                                .show(ui, |ui| {
                                    let main_response = ui.add(
                                        TextEdit::multiline(&mut self.main)
                                            .text_color(Color32::BLACK)
                                            .desired_rows(10)
                                            .font(egui::FontId::new(14.0, egui::FontFamily::Proportional))
                                            .desired_width(width)
                                            .frame(false),
                                    );

                                    if self.main.is_empty() && !main_response.has_focus() {
                                        let rect = main_response.rect;
                                        let pos = egui::pos2(rect.left(), rect.top());
                                        ui.painter().text(
                                            pos,
                                            egui::Align2::LEFT_TOP,
                                            "Votre contenu...",
                                            egui::FontId::default(),
                                            Color32::from_rgb(180, 180, 200),
                                        );
                                    }
                                });
                        });

                    // Footer boutons
                    let footer_size = Vec2::new(win_width * 0.9, 120.0);
                    let (rect, _response) = ui.allocate_exact_size(footer_size, egui::Sense::hover());
                    let mut group_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .layout(*ui.layout())
                            .max_rect(rect)
                            .ui_stack_info(egui::UiStackInfo::default()),
                    );

                    Frame::new()
                        .stroke(Stroke::new(2.0, Color32::from_rgb(200, 220, 255)))
                        .fill(Color32::WHITE)
                        .corner_radius(18.0)
                        .inner_margin(egui::vec2(14.0, 10.0))
                        .show(&mut group_ui, |ui| {
                            let width = footer_size.x;

                            ui.with_layout(egui::Layout::centered_and_justified(egui::Direction::TopDown), |ui| {
                                ui.vertical_centered(|ui| {
                                    ui.horizontal(|ui| {
                                        let btn_width = ((width - ui.spacing().item_spacing.x) / 2.0) - 14.0;

                                        // Bouton Importer
                                        if ui
                                            .add_sized([btn_width, 30.0], egui::Button::new(
                                                RichText::new("Importer")
                                                    .color(Color32::BLACK)
                                                    .strong()
                                            )
                                                .fill(Color32::LIGHT_BLUE)
                                                .corner_radius(18)
                                            ).clicked()
                                        {
                                            // --- AJOUT DÉBUT ---
                                            self.open_import_popup(); // Appel à la nouvelle méthode
                                            // --- AJOUT FIN ---
                                        }

                                        // Bouton Clear
                                        if ui
                                            .add_sized([btn_width, 30.0], egui::Button::new(
                                                RichText::new("Clear")
                                                    .color(Color32::BLACK)
                                                    .strong()
                                            )
                                                .fill(Color32::LIGHT_RED)
                                                .corner_radius(18)
                                            ).clicked()
                                        {
                                            // --- AJOUT DÉBUT ---
                                            self.clear_fields();
                                            // --- AJOUT FIN ---
                                        }

                                    });
                                    ui.add_space(10.0);

                                    // Bouton Sauvegarder
                                    if ui
                                        .add_sized([width - 28.0, 30.0], egui::Button::new(
                                            RichText::new("Sauvegarder")
                                                .color(Color32::BLACK)
                                                .strong()
                                        )
                                            .fill(Color32::LIGHT_GREEN)
                                            .corner_radius(18)
                                        ).clicked()
                                    {
                                        // --- AJOUT DÉBUT ---
                                        self.save_to_db();
                                        // --- AJOUT FIN ---
                                    }
                                });

                            });
                        });

                    // --- AJOUTS DÉBUT ---
                    // Affichage des erreurs
                    if let Some(err) = &self.error {
                        ui.vertical_centered(|ui| {
                            ui.add_space(10.0);
                            ui.label(RichText::new(err).color(Color32::RED));
                        });
                    }
                    // --- AJOUTS FIN ---
                });

                ui.add_space(35.0);
            });
    }
}

fn main() -> eframe::Result<()> {
    let icon_data = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.ico"))
        .expect("Échec du chargement d’icône");


    eframe::run_native(
        "Journal Intime",
        NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_icon(icon_data.clone())
                .with_inner_size([900.0, 700.0]),
            ..Default::default()
        },
        Box::new(|cc| {
            let ctx = cc.egui_ctx.clone();

            // --- AJOUTS DÉBUT ---
            // Déterminer le chemin de la base de données avec directories
            let db_path = if let Some(proj_dirs) = ProjectDirs::from("com", "TrouveMe", "JournalIntime") {
                // Créer le répertoire de données s'il n'existe pas
                let data_dir = proj_dirs.data_dir();
                if !data_dir.exists() {
                    std::fs::create_dir_all(data_dir).expect("Failed to create data directory");
                }
                data_dir.join("journal.db").to_string_lossy().to_string()
            } else {
                // Fallback si ProjectDirs échoue
                "journal.db".to_string()
            };
            // --- AJOUTS FIN ---

            // Charger la police
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "ComicSansMS".to_owned(),
                egui::FontData::from_static(include_bytes!("./font/ComicSansMS.ttf")).into(),
            );
            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .insert(0, "ComicSansMS".to_owned());

            ctx.set_fonts(fonts);

            // --- AJOUTS DÉBUT ---
            // Initialiser la base de données
            let db = Database::new(&db_path).ok();

            Ok(Box::new(JournalIntimer {
                title: "".to_string(),
                password: "".to_string(),
                main: "".to_string(),
                db,
                error: None,
                db_path,
                import_popup: ImportPopupState::default(),
            }))
            // --- AJOUTS FIN ---
        }),
    )

}
