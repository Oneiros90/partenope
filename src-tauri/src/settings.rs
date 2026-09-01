use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub marketplace: String,
    pub exchange_rate: f64,
    pub location: String,
    #[serde(default)]
    pub category_map: HashMap<String, String>,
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
            category_map: HashMap::new(),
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
        if self.shipping_type.trim().eq_ignore_ascii_case("Flat")
            && self.shipping_cost_1.trim().is_empty()
            && self.shipping_cost_2.trim().is_empty()
        {
            missing.push(lang.t("field.shipping_cost").into());
        }
        missing
    }
}

pub struct Marketplace {
    pub site_id: &'static str,
    pub country: &'static str,
    pub currency: &'static str,
    pub template: &'static str,
    pub default_domestic_service: &'static str,
}

pub fn marketplace(code: &str) -> Marketplace {
    match code.to_uppercase().as_str() {
        "IT" => Marketplace {
            site_id: "IT",
            country: "IT",
            currency: "EUR",
            template: "fx_category_template_EBAY_IT",
            default_domestic_service: "IT_PostePriorityMail",
        },
        "UK" => Marketplace {
            site_id: "UK",
            country: "GB",
            currency: "GBP",
            template: "fx_category_template_EBAY_GB",
            default_domestic_service: "UK_RoyalMailFirstClassStandard",
        },
        "DE" => Marketplace {
            site_id: "DE",
            country: "DE",
            currency: "EUR",
            template: "fx_category_template_EBAY_DE",
            default_domestic_service: "DE_DeutschePostBrief",
        },
        "FR" => Marketplace {
            site_id: "FR",
            country: "FR",
            currency: "EUR",
            template: "fx_category_template_EBAY_FR",
            default_domestic_service: "FR_PostOfficeLetter",
        },
        _ => Marketplace {
            site_id: "US",
            country: "US",
            currency: "USD",
            template: "fx_category_template_EBAY_US",
            default_domestic_service: "USPSFirstClass",
        },
    }
}

pub fn ebay_upload_url(code: &str) -> &'static str {
    match code.to_uppercase().as_str() {
        "IT" => "https://www.ebay.it/sh/reports",
        "UK" => "https://www.ebay.co.uk/sh/reports",
        "DE" => "https://www.ebay.de/sh/reports",
        "FR" => "https://www.ebay.fr/sh/reports",
        _ => "https://www.ebay.com/sh/reports",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upload_url_follows_marketplace() {
        assert_eq!(ebay_upload_url("IT"), "https://www.ebay.it/sh/reports");
        assert_eq!(ebay_upload_url("it"), "https://www.ebay.it/sh/reports");
        assert_eq!(ebay_upload_url("US"), "https://www.ebay.com/sh/reports");
        assert_eq!(ebay_upload_url("UK"), "https://www.ebay.co.uk/sh/reports");
        assert_eq!(ebay_upload_url("DE"), "https://www.ebay.de/sh/reports");
        assert_eq!(ebay_upload_url("FR"), "https://www.ebay.fr/sh/reports");
    }

    #[test]
    fn category_map_defaults_when_missing() {
        let json = r#"{
            "marketplace":"US","exchangeRate":1.0,"location":"Napoli",
            "conditionId":"3000","shippingType":"Flat",
            "shippingService1":"IT_PostePriorityMail","shippingCost1":"2",
            "shippingService2":"","shippingCost2":"",
            "dispatchTimeMax":"3","returnsAccepted":"ReturnsNotAccepted",
            "returnsWithin":"","refundOption":"","shippingCostPaidBy":"",
            "manufacturerName":"","manufacturerAddressLine1":"","manufacturerAddressLine2":"",
            "manufacturerCity":"","manufacturerCountry":"","manufacturerPostalCode":"",
            "manufacturerState":"","manufacturerPhone":"","manufacturerEmail":"",
            "manufacturerContactUrl":"","defaultCategory":"262042"
        }"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert!(settings.category_map.is_empty());
        assert_eq!(settings.location, "Napoli");
    }
}
