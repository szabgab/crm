use serde::Deserialize;

#[derive(Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct GoogleContact {
    #[serde(rename = "First Name", default)]
    pub first_name: String,
    #[serde(rename = "Middle Name", default)]
    pub middle_name: String,
    #[serde(rename = "Last Name", default)]
    pub last_name: String,
    #[serde(rename = "Phonetic First Name", default)]
    pub phonetic_first_name: String,
    #[serde(rename = "Phonetic Middle Name", default)]
    pub phonetic_middle_name: String,
    #[serde(rename = "Phonetic Last Name", default)]
    pub phonetic_last_name: String,
    #[serde(rename = "Name Prefix", default)]
    pub name_prefix: String,
    #[serde(rename = "Name Suffix", default)]
    pub name_suffix: String,
    #[serde(rename = "Nickname", default)]
    pub nickname: String,
    #[serde(rename = "File As", default)]
    pub file_as: String,
    #[serde(rename = "Organization Name", default)]
    pub organization_name: String,
    #[serde(rename = "Organization Title", default)]
    pub organization_title: String,
    #[serde(rename = "Organization Department", default)]
    pub organization_department: String,
    #[serde(rename = "Birthday", default)]
    pub birthday: String,
    #[serde(rename = "Notes", default)]
    pub notes: String,
    #[serde(rename = "Photo", default)]
    pub photo: String,
    #[serde(rename = "Labels", default)]
    pub labels: String,
    #[serde(rename = "E-mail 1 - Label", default)]
    pub email_1_label: String,
    #[serde(rename = "E-mail 1 - Value", default)]
    pub email_1_value: String,
    #[serde(rename = "E-mail 2 - Label", default)]
    pub email_2_label: String,
    #[serde(rename = "E-mail 2 - Value", default)]
    pub email_2_value: String,
    #[serde(rename = "E-mail 3 - Label", default)]
    pub email_3_label: String,
    #[serde(rename = "E-mail 3 - Value", default)]
    pub email_3_value: String,
    #[serde(rename = "E-mail 4 - Label", default)]
    pub email_4_label: String,
    #[serde(rename = "E-mail 4 - Value", default)]
    pub email_4_value: String,
    #[serde(rename = "Phone 1 - Label", default)]
    pub phone_1_label: String,
    #[serde(rename = "Phone 1 - Value", default)]
    pub phone_1_value: String,
    #[serde(rename = "Phone 2 - Label", default)]
    pub phone_2_label: String,
    #[serde(rename = "Phone 2 - Value", default)]
    pub phone_2_value: String,
    #[serde(rename = "Phone 3 - Label", default)]
    pub phone_3_label: String,
    #[serde(rename = "Phone 3 - Value", default)]
    pub phone_3_value: String,
    #[serde(rename = "Phone 4 - Label", default)]
    pub phone_4_label: String,
    #[serde(rename = "Phone 4 - Value", default)]
    pub phone_4_value: String,
    #[serde(rename = "Phone 5 - Label", default)]
    pub phone_5_label: String,
    #[serde(rename = "Phone 5 - Value", default)]
    pub phone_5_value: String,
    #[serde(rename = "Address 1 - Label", default)]
    pub address_1_label: String,
    #[serde(rename = "Address 1 - Formatted", default)]
    pub address_1_formatted: String,
    #[serde(rename = "Address 1 - Street", default)]
    pub address_1_street: String,
    #[serde(rename = "Address 1 - City", default)]
    pub address_1_city: String,
    #[serde(rename = "Address 1 - PO Box", default)]
    pub address_1_po_box: String,
    #[serde(rename = "Address 1 - Region", default)]
    pub address_1_region: String,
    #[serde(rename = "Address 1 - Postal Code", default)]
    pub address_1_postal_code: String,
    #[serde(rename = "Address 1 - Country", default)]
    pub address_1_country: String,
    #[serde(rename = "Address 1 - Extended Address", default)]
    pub address_1_extended_address: String,
    #[serde(rename = "Address 2 - Label", default)]
    pub address_2_label: String,
    #[serde(rename = "Address 2 - Formatted", default)]
    pub address_2_formatted: String,
    #[serde(rename = "Address 2 - Street", default)]
    pub address_2_street: String,
    #[serde(rename = "Address 2 - City", default)]
    pub address_2_city: String,
    #[serde(rename = "Address 2 - PO Box", default)]
    pub address_2_po_box: String,
    #[serde(rename = "Address 2 - Region", default)]
    pub address_2_region: String,
    #[serde(rename = "Address 2 - Postal Code", default)]
    pub address_2_postal_code: String,
    #[serde(rename = "Address 2 - Country", default)]
    pub address_2_country: String,
    #[serde(rename = "Address 2 - Extended Address", default)]
    pub address_2_extended_address: String,
    #[serde(rename = "Relation 1 - Label", default)]
    pub relation_1_label: String,
    #[serde(rename = "Relation 1 - Value", default)]
    pub relation_1_value: String,
    #[serde(rename = "Website 1 - Label", default)]
    pub website_1_label: String,
    #[serde(rename = "Website 1 - Value", default)]
    pub website_1_value: String,
    #[serde(rename = "Event 1 - Label", default)]
    pub event_1_label: String,
    #[serde(rename = "Event 1 - Value", default)]
    pub event_1_value: String,
    #[serde(rename = "Custom Field 1 - Label", default)]
    pub custom_field_1_label: String,
    #[serde(rename = "Custom Field 1 - Value", default)]
    pub custom_field_1_value: String,
}

impl GoogleContact {
    /// Returns the contact's full display name, or `"(Unnamed Contact)"` if all name parts are empty.
    pub fn display_name(&self) -> String {
        let parts: Vec<&str> = [
            self.name_prefix.trim(),
            self.first_name.trim(),
            self.middle_name.trim(),
            self.last_name.trim(),
            self.name_suffix.trim(),
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
        if parts.is_empty() {
            if !self.nickname.trim().is_empty() {
                self.nickname.trim().to_string()
            } else if !self.organization_name.trim().is_empty() {
                self.organization_name.trim().to_string()
            } else {
                "(Unnamed Contact)".to_string()
            }
        } else {
            parts.join(" ")
        }
    }

    /// Returns all non-empty `(label, value)` pairs for read-only display.
    pub fn non_empty_fields(&self) -> Vec<(String, String)> {
        let mut fields = Vec::new();
        let push_simple = |fields: &mut Vec<(String, String)>, label: &str, val: &str| {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                fields.push((label.to_string(), trimmed.to_string()));
            }
        };
        let push_pair = |fields: &mut Vec<(String, String)>, base: &str, lbl: &str, val: &str| {
            let v = val.trim();
            let l = lbl.trim();
            if !v.is_empty() {
                let key = if l.is_empty() {
                    base.to_string()
                } else {
                    format!("{base} ({l})")
                };
                fields.push((key, v.to_string()));
            }
        };

        push_simple(&mut fields, "First Name", &self.first_name);
        push_simple(&mut fields, "Middle Name", &self.middle_name);
        push_simple(&mut fields, "Last Name", &self.last_name);
        push_simple(
            &mut fields,
            "Phonetic First Name",
            &self.phonetic_first_name,
        );
        push_simple(
            &mut fields,
            "Phonetic Middle Name",
            &self.phonetic_middle_name,
        );
        push_simple(&mut fields, "Phonetic Last Name", &self.phonetic_last_name);
        push_simple(&mut fields, "Name Prefix", &self.name_prefix);
        push_simple(&mut fields, "Name Suffix", &self.name_suffix);
        push_simple(&mut fields, "Nickname", &self.nickname);
        push_simple(&mut fields, "File As", &self.file_as);
        push_simple(&mut fields, "Organization", &self.organization_name);
        push_simple(&mut fields, "Title", &self.organization_title);
        push_simple(&mut fields, "Department", &self.organization_department);
        push_simple(&mut fields, "Birthday", &self.birthday);
        push_simple(&mut fields, "Labels", &self.labels);

        for (i, (lbl, val)) in [
            (&self.email_1_label, &self.email_1_value),
            (&self.email_2_label, &self.email_2_value),
            (&self.email_3_label, &self.email_3_value),
            (&self.email_4_label, &self.email_4_value),
        ]
        .into_iter()
        .enumerate()
        {
            push_pair(&mut fields, &format!("E-mail {}", i + 1), lbl, val);
        }

        for (i, (lbl, val)) in [
            (&self.phone_1_label, &self.phone_1_value),
            (&self.phone_2_label, &self.phone_2_value),
            (&self.phone_3_label, &self.phone_3_value),
            (&self.phone_4_label, &self.phone_4_value),
            (&self.phone_5_label, &self.phone_5_value),
        ]
        .into_iter()
        .enumerate()
        {
            push_pair(&mut fields, &format!("Phone {}", i + 1), lbl, val);
        }

        let addresses = [
            (
                "Address 1",
                &self.address_1_label,
                &self.address_1_formatted,
                &self.address_1_street,
                &self.address_1_city,
                &self.address_1_po_box,
                &self.address_1_region,
                &self.address_1_postal_code,
                &self.address_1_country,
                &self.address_1_extended_address,
            ),
            (
                "Address 2",
                &self.address_2_label,
                &self.address_2_formatted,
                &self.address_2_street,
                &self.address_2_city,
                &self.address_2_po_box,
                &self.address_2_region,
                &self.address_2_postal_code,
                &self.address_2_country,
                &self.address_2_extended_address,
            ),
        ];
        for (base, lbl, formatted, street, city, po_box, region, postal, country, ext) in addresses
        {
            let value = if !formatted.trim().is_empty() {
                formatted.trim().to_string()
            } else {
                [street, ext, po_box, city, region, postal, country]
                    .into_iter()
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            push_pair(&mut fields, base, lbl, &value);
        }

        push_pair(
            &mut fields,
            "Relation 1",
            &self.relation_1_label,
            &self.relation_1_value,
        );
        push_pair(
            &mut fields,
            "Website 1",
            &self.website_1_label,
            &self.website_1_value,
        );
        push_pair(
            &mut fields,
            "Event 1",
            &self.event_1_label,
            &self.event_1_value,
        );
        push_pair(
            &mut fields,
            "Custom Field 1",
            &self.custom_field_1_label,
            &self.custom_field_1_value,
        );
        push_simple(&mut fields, "Notes", &self.notes);
        push_simple(&mut fields, "Photo", &self.photo);

        fields
    }
}

/// Reads contacts from a Google Contacts CSV export in read-only mode.
pub fn read_google_contacts(path: &str) -> anyhow::Result<Vec<GoogleContact>> {
    let mut reader = csv::Reader::from_path(path)
        .map_err(|err| anyhow::anyhow!("Failed to open Google Contacts CSV '{path}': {err}"))?;
    let mut contacts = Vec::new();
    for result in reader.deserialize() {
        let contact: GoogleContact =
            result.map_err(|err| anyhow::anyhow!("Invalid Google Contacts CSV '{path}': {err}"))?;
        contacts.push(contact);
    }
    Ok(contacts)
}
