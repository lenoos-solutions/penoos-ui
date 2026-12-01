//! A compact table of countries for the phone input: the name, the ISO 3166-1 code, the dialing
//! code, and the national number mask. In a mask each `#` is one digit, and the other characters
//! are separators shown while the user types.
//!
//! This module is internal. The phone input reads it, and nothing here is exported.

/// One country in the phone input's selector.
pub(crate) struct Country {
    pub(crate) name: &'static str,
    pub(crate) iso: &'static str,
    pub(crate) dial: &'static str,
    pub(crate) mask: &'static str,
}

impl Country {
    /// How many digits a national number in this country has.
    pub(crate) fn digit_count(&self) -> usize {
        self.mask.chars().filter(|c| *c == '#').count()
    }
}

pub(crate) const COUNTRIES: &[Country] = &[
    Country {
        name: "United States",
        iso: "US",
        dial: "+1",
        mask: "### ### ####",
    },
    Country {
        name: "Canada",
        iso: "CA",
        dial: "+1",
        mask: "### ### ####",
    },
    Country {
        name: "United Kingdom",
        iso: "GB",
        dial: "+44",
        mask: "#### ### ####",
    },
    Country {
        name: "Iran",
        iso: "IR",
        dial: "+98",
        mask: "### ### ####",
    },
    Country {
        name: "Germany",
        iso: "DE",
        dial: "+49",
        mask: "### #######",
    },
    Country {
        name: "France",
        iso: "FR",
        dial: "+33",
        mask: "# ## ## ## ##",
    },
    Country {
        name: "Italy",
        iso: "IT",
        dial: "+39",
        mask: "### ### ####",
    },
    Country {
        name: "Spain",
        iso: "ES",
        dial: "+34",
        mask: "### ### ###",
    },
    Country {
        name: "Netherlands",
        iso: "NL",
        dial: "+31",
        mask: "# ########",
    },
    Country {
        name: "Sweden",
        iso: "SE",
        dial: "+46",
        mask: "## ### ## ##",
    },
    Country {
        name: "Norway",
        iso: "NO",
        dial: "+47",
        mask: "### ## ###",
    },
    Country {
        name: "Turkey",
        iso: "TR",
        dial: "+90",
        mask: "### ### ## ##",
    },
    Country {
        name: "United Arab Emirates",
        iso: "AE",
        dial: "+971",
        mask: "## ### ####",
    },
    Country {
        name: "Saudi Arabia",
        iso: "SA",
        dial: "+966",
        mask: "## ### ####",
    },
    Country {
        name: "Iraq",
        iso: "IQ",
        dial: "+964",
        mask: "### ### ####",
    },
    Country {
        name: "Egypt",
        iso: "EG",
        dial: "+20",
        mask: "### ### ####",
    },
    Country {
        name: "India",
        iso: "IN",
        dial: "+91",
        mask: "##### #####",
    },
    Country {
        name: "China",
        iso: "CN",
        dial: "+86",
        mask: "### #### ####",
    },
    Country {
        name: "Japan",
        iso: "JP",
        dial: "+81",
        mask: "## #### ####",
    },
    Country {
        name: "South Korea",
        iso: "KR",
        dial: "+82",
        mask: "## #### ####",
    },
    Country {
        name: "Australia",
        iso: "AU",
        dial: "+61",
        mask: "### ### ###",
    },
    Country {
        name: "Brazil",
        iso: "BR",
        dial: "+55",
        mask: "## ##### ####",
    },
    Country {
        name: "Mexico",
        iso: "MX",
        dial: "+52",
        mask: "## #### ####",
    },
    Country {
        name: "Russia",
        iso: "RU",
        dial: "+7",
        mask: "### ### ## ##",
    },
    Country {
        name: "Pakistan",
        iso: "PK",
        dial: "+92",
        mask: "### #######",
    },
];

/// The country with ISO code `iso`, if the table has it.
pub(crate) fn find(iso: &str) -> Option<&'static Country> {
    COUNTRIES.iter().find(|country| country.iso == iso)
}
