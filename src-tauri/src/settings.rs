use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub marketplace: String,
    pub exchange_rate: f64,
    pub location: String,
    pub default_category: String,
    pub condition_id: String,
    pub shipping_type: String,
    pub shipping_service_1: String,
    pub shipping_cost_1: String,
    pub shipping_service_2: String,
    pub shipping_cost_2: String,
    pub dispatch_time_max: String,
    pub returns_accepted: String,
    pub returns_within: String,
    pub refund_option: String,
    pub shipping_cost_paid_by: String,
    pub manufacturer_name: String,
    pub manufacturer_address_line1: String,
    pub manufacturer_address_line2: String,
    pub manufacturer_city: String,
    pub manufacturer_country: String,
    pub manufacturer_postal_code: String,
    pub manufacturer_state: String,
    pub manufacturer_phone: String,
    pub manufacturer_email: String,
    pub manufacturer_contact_url: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            marketplace: "US".into(),
            exchange_rate: 1.0,
            location: String::new(),
            default_category: "262042".into(),
            condition_id: "3000".into(),
            shipping_type: "Flat".into(),
            shipping_service_1: String::new(),
            shipping_cost_1: String::new(),
            shipping_service_2: String::new(),
            shipping_cost_2: String::new(),
            dispatch_time_max: String::new(),
            returns_accepted: String::new(),
            returns_within: String::new(),
            refund_option: String::new(),
            shipping_cost_paid_by: String::new(),
            manufacturer_name: String::new(),
            manufacturer_address_line1: String::new(),
            manufacturer_address_line2: String::new(),
            manufacturer_city: String::new(),
            manufacturer_country: String::new(),
            manufacturer_postal_code: String::new(),
            manufacturer_state: String::new(),
            manufacturer_phone: String::new(),
            manufacturer_email: String::new(),
            manufacturer_contact_url: String::new(),
        }
    }
}

impl Settings {
    pub fn missing_required(&self, lang: crate::i18n::Lang) -> Vec<String> {
        let mut missing = Vec::new();
        if self.location.trim().is_empty() {
            missing.push(lang.t("field.location").into());
        }
        if self.dispatch_time_max.trim().is_empty() {
            missing.push(lang.t("field.dispatch").into());
        }
        if self.returns_accepted.trim().is_empty() {
            missing.push(lang.t("field.returns").into());
        }
        if self.shipping_type.trim().is_empty() {
            missing.push(lang.t("field.shipping_type").into());
        }
        if self.shipping_service_1.trim().is_empty() {
            missing.push(lang.t("field.shipping_service").into());
        }
        missing
    }
}

pub struct Marketplace {
    pub site_id: &'static str,
    pub country: &'static str,
    pub currency: &'static str,
    pub template: &'static str,
}

pub fn marketplace(code: &str) -> Marketplace {
    match code.to_uppercase().as_str() {
        "IT" => Marketplace {
            site_id: "IT",
            country: "IT",
            currency: "EUR",
            template: "fx_category_template_EBAY_IT",
        },
        "UK" => Marketplace {
            site_id: "UK",
            country: "GB",
            currency: "GBP",
            template: "fx_category_template_EBAY_GB",
        },
        "DE" => Marketplace {
            site_id: "DE",
            country: "DE",
            currency: "EUR",
            template: "fx_category_template_EBAY_DE",
        },
        "FR" => Marketplace {
            site_id: "FR",
            country: "FR",
            currency: "EUR",
            template: "fx_category_template_EBAY_FR",
        },
        _ => Marketplace {
            site_id: "US",
            country: "US",
            currency: "USD",
            template: "fx_category_template_EBAY_US",
        },
    }
}
