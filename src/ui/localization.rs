use super::UiFontSize;
use crate::{
    domain::{LayoutKind, PatternDirection, PieceId, RotationMode, Unit},
    import::CsvImportResult,
    optimizer::{OptimizeError, OptimizerEffort},
    project_io::PROJECT_FILE_EXTENSION,
};
use std::fmt::Write as _;

pub(super) const VALIDATION_ERROR_PREFIX_EN: &str = "Input error:";
pub(super) const VALIDATION_ERROR_PREFIX_DE: &str = "Eingabefehler:";

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum UiLanguage {
    #[default]
    English,
    German,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct UiTexts {
    pub(super) language: UiLanguage,
}

#[allow(clippy::match_same_arms)]
impl UiTexts {
    pub(super) fn new(language: UiLanguage) -> Self {
        Self { language }
    }

    pub(super) fn project_panel_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Project / Input",
            UiLanguage::German => "Projekt / Eingabe",
        }
    }

    pub(super) fn project_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Project",
            UiLanguage::German => "Projekt",
        }
    }

    pub(super) fn project_settings_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Project settings",
            UiLanguage::German => "Projektparameter",
        }
    }

    pub(super) fn language_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Language",
            UiLanguage::German => "Sprache",
        }
    }

    pub(super) fn unit_setting_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Unit",
            UiLanguage::German => "Einheit",
        }
    }

    pub(super) fn kerf_width_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Kerf width",
            UiLanguage::German => "Schnittfuge / Kerf",
        }
    }

    pub(super) fn layout_setting_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Layout",
            UiLanguage::German => "Layout",
        }
    }

    pub(super) fn optimizer_effort_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Optimizer effort",
            UiLanguage::German => "Optimizer-Effort",
        }
    }

    pub(super) fn font_size_setting_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Font size",
            UiLanguage::German => "Schriftgröße",
        }
    }

    pub(super) fn layout_help(self) -> &'static str {
        match self.language {
            UiLanguage::English => {
                "Guillotine and Nested are available; Nested creates non-guillotine rectangular layouts."
            }
            UiLanguage::German => {
                "Guillotine und Nested sind verfügbar; Nested erzeugt nicht-guillotinierende Rechtecklayouts."
            }
        }
    }

    pub(super) fn optimize_button(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Optimize",
            UiLanguage::German => "Optimieren",
        }
    }

    pub(super) fn effort_status_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Effort",
            UiLanguage::German => "Effort",
        }
    }

    pub(super) fn deterministic_hint(self) -> &'static str {
        match self.language {
            UiLanguage::English => {
                "Deterministic: same input and same effort produce reproducible runs."
            }
            UiLanguage::German => {
                "Deterministisch: gleiche Eingabe und gleicher Effort liefern reproduzierbare Läufe."
            }
        }
    }

    pub(super) fn ready_status(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Ready",
            UiLanguage::German => "Bereit",
        }
    }

    pub(super) fn unsaved_project_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Unsaved",
            UiLanguage::German => "Nicht gespeichert",
        }
    }

    pub(super) fn saved_project_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Saved",
            UiLanguage::German => "Gespeichert",
        }
    }

    pub(super) fn changed_project_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Changed",
            UiLanguage::German => "Geändert",
        }
    }

    pub(super) fn no_selection_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "No selection",
            UiLanguage::German => "Keine Auswahl",
        }
    }

    pub(super) fn selection_prefix(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Selection",
            UiLanguage::German => "Auswahl",
        }
    }

    pub(super) fn solution_piece_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Solution piece",
            UiLanguage::German => "Lösungsteil",
        }
    }

    pub(super) fn unit_label(self, unit: Unit) -> &'static str {
        match (self.language, unit) {
            (_, Unit::Millimeter) => "mm",
            (UiLanguage::English, Unit::Inch) => "inch",
            (UiLanguage::English, Unit::Foot) => "foot",
            (UiLanguage::German, Unit::Inch) => "Zoll",
            (UiLanguage::German, Unit::Foot) => "Fuß",
        }
    }

    pub(super) fn layout_label(layout: LayoutKind) -> &'static str {
        match layout {
            LayoutKind::Guillotine => "Guillotine",
            LayoutKind::Nested => "Nested",
        }
    }

    pub(super) fn effort_label(self, effort: OptimizerEffort) -> &'static str {
        match (self.language, effort) {
            (UiLanguage::English, OptimizerEffort::Fast) => "Fast",
            (UiLanguage::English, OptimizerEffort::Balanced) => "Balanced",
            (UiLanguage::English, OptimizerEffort::Thorough) => "Thorough",
            (UiLanguage::German, OptimizerEffort::Fast) => "Schnell",
            (UiLanguage::German, OptimizerEffort::Balanced) => "Ausgewogen",
            (UiLanguage::German, OptimizerEffort::Thorough) => "Gründlich",
        }
    }

    pub(super) fn font_size_label(self, font_size: UiFontSize) -> &'static str {
        match (self.language, font_size) {
            (UiLanguage::English, UiFontSize::Compact) => "Compact",
            (_, UiFontSize::Normal) => "Normal",
            (UiLanguage::English, UiFontSize::Large) => "Large",
            (UiLanguage::German, UiFontSize::Compact) => "Kompakt",
            (UiLanguage::German, UiFontSize::Large) => "Groß",
        }
    }

    pub(super) fn empty_optimize_input_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => {
                "Add at least one stock piece and one cut piece before optimizing"
            }
            UiLanguage::German => {
                "Zum Optimieren mindestens ein Rohteil und einen Zuschnitt anlegen"
            }
        }
    }

    pub(super) fn optimize_error_message(
        self,
        error: OptimizeError,
        effort: OptimizerEffort,
    ) -> String {
        match error {
            OptimizeError::EmptyInput => match self.language {
                UiLanguage::English => "No optimizable input".to_string(),
                UiLanguage::German => "Keine optimierbaren Eingaben".to_string(),
            },
            OptimizeError::NoSolution => self.no_solution_message(effort),
            OptimizeError::InvalidProject(message) => match self.language {
                UiLanguage::English => format!("Invalid project: {message}"),
                UiLanguage::German => format!("Ungültiges Projekt: {message}"),
            },
        }
    }

    pub(super) fn no_solution_message(self, effort: OptimizerEffort) -> String {
        match (self.language, effort) {
            (UiLanguage::English, OptimizerEffort::Fast) => {
                "No solution found with Fast effort. Try Balanced or Thorough before assuming the project cannot be cut.".to_string()
            }
            (UiLanguage::English, OptimizerEffort::Balanced) => {
                "No solution found with Balanced effort. Try Thorough before assuming the project cannot be cut.".to_string()
            }
            (UiLanguage::English, OptimizerEffort::Thorough) => {
                "No solution found for the current input with Thorough effort.".to_string()
            }
            (UiLanguage::German, OptimizerEffort::Fast) => {
                "Mit Optimierungsstufe Schnell wurde keine Lösung gefunden. Versuche Ausgewogen oder Gründlich, bevor du annimmst, dass das Projekt nicht zuschneidbar ist.".to_string()
            }
            (UiLanguage::German, OptimizerEffort::Balanced) => {
                "Mit Optimierungsstufe Ausgewogen wurde keine Lösung gefunden. Versuche Gründlich, bevor du annimmst, dass das Projekt nicht zuschneidbar ist.".to_string()
            }
            (UiLanguage::German, OptimizerEffort::Thorough) => {
                "Mit Optimierungsstufe Gründlich wurde keine Lösung für die aktuellen Eingaben gefunden.".to_string()
            }
        }
    }

    pub(super) fn project_file_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Project file",
            UiLanguage::German => "Projektdatei",
        }
    }

    pub(super) fn project_file_filter_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Freecut project",
            UiLanguage::German => "Freecut-Projekt",
        }
    }

    pub(super) fn path_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Path",
            UiLanguage::German => "Pfad",
        }
    }

    pub(super) fn save_project_button(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Save project",
            UiLanguage::German => "Projekt speichern",
        }
    }

    pub(super) fn load_project_button(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Load project",
            UiLanguage::German => "Projekt laden",
        }
    }

    pub(super) fn reset_project_button(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Reset project",
            UiLanguage::German => "Projekt zurücksetzen",
        }
    }

    pub(super) fn reset_confirmation_title(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Start a new project?",
            UiLanguage::German => "Neues Projekt starten?",
        }
    }

    pub(super) fn reset_confirmation_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Discard unsaved changes and start fresh?",
            UiLanguage::German => "Nicht gespeicherte Änderungen verwerfen und neu beginnen?",
        }
    }

    pub(super) fn cancel_button(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Cancel",
            UiLanguage::German => "Abbrechen",
        }
    }

    pub(super) fn confirm_reset_button(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Reset",
            UiLanguage::German => "Zurücksetzen",
        }
    }

    pub(super) fn native_project_file_hint(self) -> String {
        match self.language {
            UiLanguage::English => format!(
                "Native project file: JSON (*.{PROJECT_FILE_EXTENSION}); no hidden autosave path."
            ),
            UiLanguage::German => format!(
                "Native Projektdatei: JSON (*.{PROJECT_FILE_EXTENSION}); kein versteckter Auto-Speicherpfad."
            ),
        }
    }

    pub(super) fn project_file_empty_save_path_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Project file: enter a save path",
            UiLanguage::German => "Projektdatei: Bitte einen Speicherpfad angeben",
        }
    }

    pub(super) fn project_file_saved_message(self, path: &str) -> String {
        match self.language {
            UiLanguage::English => format!("Project file saved: {path}"),
            UiLanguage::German => format!("Projektdatei gespeichert: {path}"),
        }
    }

    pub(super) fn project_file_save_failed_message(self, error: impl std::fmt::Display) -> String {
        match self.language {
            UiLanguage::English => format!("Project file: save failed: {error}"),
            UiLanguage::German => format!("Projektdatei: Speichern fehlgeschlagen: {error}"),
        }
    }

    pub(super) fn project_file_empty_load_path_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Project file: enter a load path",
            UiLanguage::German => "Projektdatei: Bitte einen Ladepfad angeben",
        }
    }

    pub(super) fn project_file_loaded_message(self, path: &str) -> String {
        match self.language {
            UiLanguage::English => format!("Project file loaded: {path}"),
            UiLanguage::German => format!("Projektdatei geladen: {path}"),
        }
    }

    pub(super) fn project_file_load_failed_message(self, error: impl std::fmt::Display) -> String {
        match self.language {
            UiLanguage::English => format!("Project file: load failed: {error}"),
            UiLanguage::German => format!("Projektdatei: Laden fehlgeschlagen: {error}"),
        }
    }

    pub(super) fn csv_import_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "CSV import",
            UiLanguage::German => "CSV-Import",
        }
    }

    pub(super) fn csv_files_filter_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "CSV files",
            UiLanguage::German => "CSV-Dateien",
        }
    }

    pub(super) fn csv_import_button(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Import CSV",
            UiLanguage::German => "CSV importieren",
        }
    }

    pub(super) fn csv_import_hint(self) -> &'static str {
        match self.language {
            UiLanguage::English => {
                "Schema: docs/csv-import-schema.md · valid rows are imported even when other rows have errors."
            }
            UiLanguage::German => {
                "Schema: docs/csv-import-schema.md · gültige Zeilen werden trotz Zeilenfehlern übernommen."
            }
        }
    }

    pub(super) fn csv_import_empty_path_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => "CSV import: enter a file path",
            UiLanguage::German => "CSV-Import: Bitte einen Dateipfad angeben",
        }
    }

    pub(super) fn csv_import_read_failed_message(self, error: impl std::fmt::Display) -> String {
        match self.language {
            UiLanguage::English => format!("CSV import: file could not be read: {error}"),
            UiLanguage::German => format!("CSV-Import: Datei konnte nicht gelesen werden: {error}"),
        }
    }

    pub(super) fn csv_import_summary(self, result: &CsvImportResult) -> String {
        let mut summary = match self.language {
            UiLanguage::English => format!(
                "CSV import: {} cut piece(s), {} stock piece(s), {} error(s)",
                result.cut_pieces.len(),
                result.stock_pieces.len(),
                result.errors.len()
            ),
            UiLanguage::German => format!(
                "CSV-Import: {} Zuschnitt(e), {} Rohteil(e), {} Fehler",
                result.cut_pieces.len(),
                result.stock_pieces.len(),
                result.errors.len()
            ),
        };

        for error in result.errors.iter().take(3) {
            match self.language {
                UiLanguage::English => {
                    let _ = write!(summary, "; line {}: {}", error.line, error.message);
                }
                UiLanguage::German => {
                    let _ = write!(summary, "; Zeile {}: {}", error.line, error.message);
                }
            }
        }

        if result.errors.len() > 3 {
            match self.language {
                UiLanguage::English => {
                    let _ = write!(summary, "; … {} more", result.errors.len() - 3);
                }
                UiLanguage::German => {
                    let _ = write!(summary, "; … {} weitere", result.errors.len() - 3);
                }
            }
        }

        summary
    }

    pub(super) fn stock_editor_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Stock pieces",
            UiLanguage::German => "Rohteile",
        }
    }

    pub(super) fn add_stock_button(self) -> &'static str {
        match self.language {
            UiLanguage::English => "+ Stock",
            UiLanguage::German => "+ Rohteil",
        }
    }

    pub(super) fn delete_all_stock_button(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Delete all stock",
            UiLanguage::German => "Alle Rohteile löschen",
        }
    }

    pub(super) fn no_stock_pieces_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "No stock pieces yet.",
            UiLanguage::German => "Noch keine Rohteile.",
        }
    }

    pub(super) fn cut_editor_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Cut pieces",
            UiLanguage::German => "Zuschnitte",
        }
    }

    pub(super) fn cut_piece_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Cut piece",
            UiLanguage::German => "Zuschnitt",
        }
    }

    pub(super) fn add_cut_button(self) -> &'static str {
        match self.language {
            UiLanguage::English => "+ Cut",
            UiLanguage::German => "+ Zuschnitt",
        }
    }

    pub(super) fn delete_all_parts_button(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Delete all parts",
            UiLanguage::German => "Alle Zuschnitte löschen",
        }
    }

    pub(super) fn no_cut_pieces_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "No cut pieces yet.",
            UiLanguage::German => "Noch keine Zuschnitte.",
        }
    }

    pub(super) fn width_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Width",
            UiLanguage::German => "Breite",
        }
    }

    pub(super) fn length_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Length",
            UiLanguage::German => "Länge",
        }
    }

    pub(super) fn quantity_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Quantity",
            UiLanguage::German => "Menge",
        }
    }

    pub(super) fn pattern_setting_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Pattern",
            UiLanguage::German => "Maserung",
        }
    }

    pub(super) fn status_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Status",
            UiLanguage::German => "Status",
        }
    }

    pub(super) fn label_column_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Label",
            UiLanguage::German => "Label",
        }
    }

    pub(super) fn id_column_label() -> &'static str {
        "ID"
    }

    pub(super) fn rotation_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Rotation",
            UiLanguage::German => "Rotation",
        }
    }

    pub(super) fn rotatable_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "rotatable",
            UiLanguage::German => "drehbar",
        }
    }

    pub(super) fn rotation_mode_label(self, mode: RotationMode) -> &'static str {
        match (self.language, mode) {
            (UiLanguage::English, RotationMode::None) => "None",
            (UiLanguage::English, RotationMode::PerPart) => "Per part",
            (UiLanguage::English, RotationMode::All) => "All",
            (UiLanguage::German, RotationMode::None) => "Keine",
            (UiLanguage::German, RotationMode::PerPart) => "Pro Teil",
            (UiLanguage::German, RotationMode::All) => "Alle",
        }
    }

    pub(super) fn delete_button(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Delete",
            UiLanguage::German => "Löschen",
        }
    }

    pub(super) fn width_prefix(self) -> &'static str {
        match self.language {
            UiLanguage::English => "w ",
            UiLanguage::German => "b ",
        }
    }

    pub(super) fn length_prefix(self) -> &'static str {
        match self.language {
            UiLanguage::English => "l ",
            UiLanguage::German => "l ",
        }
    }

    pub(super) fn quantity_prefix(self) -> &'static str {
        match self.language {
            UiLanguage::English => "q ",
            UiLanguage::German => "m ",
        }
    }

    pub(super) fn pattern_label(self, pattern: PatternDirection) -> &'static str {
        match (self.language, pattern) {
            (UiLanguage::English, PatternDirection::None) => "none",
            (UiLanguage::English, PatternDirection::ParallelToWidth) => "parallel width",
            (UiLanguage::English, PatternDirection::ParallelToLength) => "parallel length",
            (UiLanguage::German, PatternDirection::None) => "keine",
            (UiLanguage::German, PatternDirection::ParallelToWidth) => "parallel Breite",
            (UiLanguage::German, PatternDirection::ParallelToLength) => "parallel Länge",
        }
    }

    pub(super) fn validation_ok_label() -> &'static str {
        "ok"
    }

    pub(super) fn dimension_validation_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Dimensions > 0",
            UiLanguage::German => "Maße > 0",
        }
    }

    pub(super) fn quantity_validation_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Quantity > 0",
            UiLanguage::German => "Menge > 0",
        }
    }

    pub(super) fn missing_label_validation_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Label missing",
            UiLanguage::German => "Label fehlt",
        }
    }

    pub(super) fn validation_error_prefix(self) -> &'static str {
        match self.language {
            UiLanguage::English => VALIDATION_ERROR_PREFIX_EN,
            UiLanguage::German => VALIDATION_ERROR_PREFIX_DE,
        }
    }

    pub(super) fn pdf_export_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "PDF export",
            UiLanguage::German => "PDF-Export",
        }
    }

    pub(super) fn pdf_files_filter_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "PDF files",
            UiLanguage::German => "PDF-Dateien",
        }
    }

    pub(super) fn pdf_export_button(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Export PDF",
            UiLanguage::German => "PDF exportieren",
        }
    }

    pub(super) fn open_pdf_after_export_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Open PDF after export",
            UiLanguage::German => "PDF nach dem Export öffnen",
        }
    }

    pub(super) fn pdf_export_hint(self) -> &'static str {
        match self.language {
            UiLanguage::English => {
                "Exports the currently displayed solution as a PDF; file dialog may follow in UX polish."
            }
            UiLanguage::German => {
                "Exportiert die aktuell angezeigte Lösung als PDF; File-Dialog folgt frühestens in der UX-Politur."
            }
        }
    }

    pub(super) fn pdf_export_empty_path_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => "PDF export: enter an export path",
            UiLanguage::German => "PDF-Export: Bitte einen Exportpfad angeben",
        }
    }

    pub(super) fn pdf_export_missing_solution_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => "PDF export: no solution available to export",
            UiLanguage::German => "PDF-Export: Keine Lösung zum Exportieren vorhanden",
        }
    }

    pub(super) fn pdf_exported_message(self, path: &str) -> String {
        match self.language {
            UiLanguage::English => format!("PDF exported: {path}"),
            UiLanguage::German => format!("PDF exportiert: {path}"),
        }
    }

    pub(super) fn pdf_exported_and_opened_message(self, path: &str) -> String {
        match self.language {
            UiLanguage::English => format!("PDF exported and opened: {path}"),
            UiLanguage::German => format!("PDF exportiert und geöffnet: {path}"),
        }
    }

    pub(super) fn pdf_export_open_failed_message(
        self,
        path: &str,
        error: impl std::fmt::Display,
    ) -> String {
        match self.language {
            UiLanguage::English => {
                format!("PDF exported but could not be opened: {path}: {error}")
            }
            UiLanguage::German => {
                format!("PDF exportiert, aber konnte nicht geöffnet werden: {path}: {error}")
            }
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    pub(super) fn unsupported_pdf_open_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => "opening PDFs is not supported on this platform",
            UiLanguage::German => "Das Öffnen von PDFs wird auf dieser Plattform nicht unterstützt",
        }
    }

    pub(super) fn pdf_export_failed_message(self, error: impl std::fmt::Display) -> String {
        match self.language {
            UiLanguage::English => format!("PDF export failed: {error}"),
            UiLanguage::German => format!("PDF-Export fehlgeschlagen: {error}"),
        }
    }

    pub(super) fn solution_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Solution",
            UiLanguage::German => "Lösung",
        }
    }

    pub(super) fn sheets_count_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Sheets",
            UiLanguage::German => "Sheets",
        }
    }

    pub(super) fn fitness_label() -> &'static str {
        "Fitness"
    }

    pub(super) fn not_available_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "n/a",
            UiLanguage::German => "n/a",
        }
    }

    pub(super) fn no_solution_sheets_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Solution contains no sheets.",
            UiLanguage::German => "Lösung enthält keine Sheets.",
        }
    }

    pub(super) fn no_solution_yet_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => "No solution calculated yet.",
            UiLanguage::German => "Noch keine Lösung berechnet.",
        }
    }

    pub(super) fn sheet_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Sheet",
            UiLanguage::German => "Sheet",
        }
    }

    pub(super) fn stock_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Stock",
            UiLanguage::German => "Rohteil",
        }
    }

    pub(super) fn cuts_count_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "cut(s)",
            UiLanguage::German => "Zuschnitt(e)",
        }
    }

    pub(super) fn waste_count_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "waste rect(s)",
            UiLanguage::German => "Restfläche(n)",
        }
    }

    pub(super) fn invalid_sheet_dimensions_message(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Sheet has invalid dimensions.",
            UiLanguage::German => "Sheet hat ungültige Maße.",
        }
    }

    pub(super) fn selected_input_cut_hint(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Input cut selected; matching solution pieces are highlighted.",
            UiLanguage::German => {
                "Eingabe-Zuschnitt ausgewählt; passende Lösungsteile sind hervorgehoben."
            }
        }
    }

    pub(super) fn click_solution_piece_hint(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Click a cut rectangle in the solution to see details.",
            UiLanguage::German => {
                "Klicke ein Zuschnitt-Rechteck in der Lösung, um Details zu sehen."
            }
        }
    }

    pub(super) fn selected_cut_piece_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Selected cut piece",
            UiLanguage::German => "Ausgewählter Zuschnitt",
        }
    }

    pub(super) fn input_id_label_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Input ID / label",
            UiLanguage::German => "Eingabe-ID / Label",
        }
    }

    pub(super) fn input_dimensions_quantity_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Input dimensions / quantity",
            UiLanguage::German => "Eingabe-Maße / Menge",
        }
    }

    pub(super) fn quantity_value_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "quantity",
            UiLanguage::German => "Menge",
        }
    }

    pub(super) fn pattern_rotation_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Pattern / rotation",
            UiLanguage::German => "Maserung / Rotation",
        }
    }

    pub(super) fn fixed_rotation_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "fixed",
            UiLanguage::German => "fix",
        }
    }

    pub(super) fn missing_input_cut_piece_message(self, id: PieceId) -> String {
        match self.language {
            UiLanguage::English => format!("No input cut piece with ID #{} found.", id.0),
            UiLanguage::German => format!("Kein Eingabe-Zuschnitt mit ID #{} gefunden.", id.0),
        }
    }

    pub(super) fn position_dimensions_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Position / dimensions",
            UiLanguage::German => "Position / Maße",
        }
    }

    pub(super) fn position_dimensions_value(
        x: impl std::fmt::Display,
        y: impl std::fmt::Display,
        width: impl std::fmt::Display,
        length: impl std::fmt::Display,
    ) -> String {
        format!("x {x}, y {y}, {width} x {length}")
    }

    pub(super) fn placed_heading(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Placed",
            UiLanguage::German => "Platziert",
        }
    }

    pub(super) fn pattern_value_prefix(self) -> &'static str {
        match self.language {
            UiLanguage::English => "Pattern",
            UiLanguage::German => "Maserung",
        }
    }

    pub(super) fn rotated_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "rotated",
            UiLanguage::German => "rotiert",
        }
    }

    pub(super) fn not_rotated_label(self) -> &'static str {
        match self.language {
            UiLanguage::English => "not rotated",
            UiLanguage::German => "nicht rotiert",
        }
    }
}
