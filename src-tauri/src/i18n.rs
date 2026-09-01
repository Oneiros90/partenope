#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    It,
}

impl Lang {
    pub fn from_tag(tag: &str) -> Self {
        if tag.to_ascii_lowercase().starts_with("it") {
            Self::It
        } else {
            Self::En
        }
    }

    pub fn system() -> Self {
        Self::from_tag(&sys_locale::get_locale().unwrap_or_else(|| "en".into()))
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::It => "it",
        }
    }

    pub fn t(self, key: &str) -> &'static str {
        match (self, key) {
            (Self::En, "settings.dir") => "Settings folder is not available: {error}",
            (Self::It, "settings.dir") => "Cartella impostazioni non disponibile: {error}",
            (Self::En, "settings.mkdir") => "Could not create the settings folder: {error}",
            (Self::It, "settings.mkdir") => "Impossibile creare la cartella: {error}",
            (Self::En, "settings.read") => "Could not read settings: {error}",
            (Self::It, "settings.read") => "Lettura impostazioni fallita: {error}",
            (Self::En, "settings.serialize") => "Could not serialize settings: {error}",
            (Self::It, "settings.serialize") => "Serializzazione impostazioni fallita: {error}",
            (Self::En, "settings.write") => "Could not save settings: {error}",
            (Self::It, "settings.write") => "Salvataggio impostazioni fallito: {error}",
            (Self::En, "path.invalid") => "Invalid file path: {error}",
            (Self::It, "path.invalid") => "Percorso file non valido: {error}",
            (Self::En, "dialog.open") => "Choose Delcampe CSV",
            (Self::It, "dialog.open") => "Scegli il CSV Delcampe",
            (Self::En, "dialog.save") => "Save eBay CSV",
            (Self::It, "dialog.save") => "Salva CSV eBay",
            (Self::En, "ebay.open") => "Could not open eBay: {error}",
            (Self::It, "ebay.open") => "Impossibile aprire eBay: {error}",
            (Self::En, "csv.read") => "Could not read the CSV: {error}",
            (Self::It, "csv.read") => "Impossibile leggere il CSV: {error}",
            (Self::En, "csv.invalid") => "Invalid Delcampe CSV (row {row}): {error}",
            (Self::It, "csv.invalid") => "CSV Delcampe non valido (riga {row}): {error}",
            (Self::En, "csv.empty") => "The Delcampe CSV has no listings",
            (Self::It, "csv.empty") => "Il CSV Delcampe non contiene annunci",
            (Self::En, "csv.write") => "Could not create the eBay file: {error}",
            (Self::It, "csv.write") => "Impossibile creare il file eBay: {error}",
            (Self::En, "csv.bom") => "Could not write BOM: {error}",
            (Self::It, "csv.bom") => "Scrittura BOM fallita: {error}",
            (Self::En, "csv.info") => "Could not write Info header: {error}",
            (Self::It, "csv.info") => "Scrittura header Info fallita: {error}",
            (Self::En, "csv.headers") => "Could not write column headers: {error}",
            (Self::It, "csv.headers") => "Scrittura intestazioni fallita: {error}",
            (Self::En, "csv.row") => "Could not write a listing row: {error}",
            (Self::It, "csv.row") => "Scrittura riga fallita: {error}",
            (Self::En, "csv.flush") => "Could not finish the eBay CSV: {error}",
            (Self::It, "csv.flush") => "Chiusura CSV eBay fallita: {error}",
            (Self::En, "missing.prefix") => "Fill in the required settings: {fields}",
            (Self::It, "missing.prefix") => "Compila le impostazioni obbligatorie: {fields}",
            (Self::En, "field.location") => "Location (*Location)",
            (Self::It, "field.location") => "Località (*Location)",
            (Self::En, "field.dispatch") => "Dispatch days (*DispatchTimeMax)",
            (Self::It, "field.dispatch") => "Giorni alla spedizione (*DispatchTimeMax)",
            (Self::En, "field.returns") => "Returns (*ReturnsAcceptedOption)",
            (Self::It, "field.returns") => "Resi (*ReturnsAcceptedOption)",
            (Self::En, "field.shipping_type") => "Shipping type (ShippingType)",
            (Self::It, "field.shipping_type") => "Tipo spedizione (ShippingType)",
            (Self::En, "field.shipping_service") => "Shipping service 1",
            (Self::It, "field.shipping_service") => "Servizio di spedizione 1",
            (Self::En, "field.shipping_cost") => "Shipping cost",
            (Self::It, "field.shipping_cost") => "Costo di spedizione",
            (Self::En, "warn.empty_title") => "Row {row}: empty title",
            (Self::It, "warn.empty_title") => "Riga {row}: titolo vuoto",
            (Self::En, "warn.missing_image") => "Row {row}: missing image ({title})",
            (Self::It, "warn.missing_image") => "Riga {row}: immagine mancante ({title})",
            (Self::En, "warn.title_will_truncate") => {
                "Row {row}: title longer than {max} characters, it will be truncated"
            }
            (Self::It, "warn.title_will_truncate") => {
                "Riga {row}: titolo oltre {max} caratteri, verrà troncato"
            }
            (Self::En, "warn.skipped") => "Row {row}: skipped (empty title)",
            (Self::It, "warn.skipped") => "Riga {row}: saltata (titolo vuoto)",
            (Self::En, "warn.no_image") => "Row {row}: no image — {title}",
            (Self::It, "warn.no_image") => "Riga {row}: nessuna immagine — {title}",
            (Self::En, "warn.no_rate") => {
                "Row {row}: currency {from} → {to} with no exchange rate (1.0)"
            }
            (Self::It, "warn.no_rate") => {
                "Riga {row}: valuta {from} → {to} senza tasso di cambio (1.0)"
            }
            (Self::En, "warn.truncated") => "Row {row}: title truncated to {max} characters",
            (Self::It, "warn.truncated") => "Riga {row}: titolo troncato a {max} caratteri",
            (Self::En, "warn.unmapped_category") => {
                "Row {row}: no eBay category mapped for Delcampe {category}, using 262042"
            }
            (Self::It, "warn.unmapped_category") => {
                "Riga {row}: nessuna categoria eBay per Delcampe {category}, uso 262042"
            }
            (Self::En, "http.fetch") => "Could not download: {error}",
            (Self::It, "http.fetch") => "Download fallito: {error}",
            _ => "",
        }
    }

    pub fn fmt(self, key: &str, pairs: &[(&str, &str)]) -> String {
        let mut out = self.t(key).to_string();
        for (name, value) in pairs {
            out = out.replace(&format!("{{{name}}}"), value);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::Lang;

    #[test]
    fn italian_tag_maps_to_it() {
        assert_eq!(Lang::from_tag("it-IT"), Lang::It);
        assert_eq!(Lang::from_tag("IT"), Lang::It);
        assert_eq!(Lang::from_tag("en-US"), Lang::En);
        assert_eq!(Lang::from_tag("de-DE"), Lang::En);
    }
}
