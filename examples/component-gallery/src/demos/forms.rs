//! Demos for form controls.

use penoos_ui_components::{
    AutoField, AutoFormProps, ChipsProps, ComboboxProps, DatePickerProps, DropzoneProps, FormProps,
    InputKind, MultiSelectProps, OtpInputProps, PhoneInputProps, RadioOption, RadioProps,
    SelectOption, SelectProps, SliderProps, TextFieldProps, TextareaProps, ToggleProps, auto_form,
    checkbox, checkbox_group, chips, combobox, date_picker, dropzone, form_with, label_required,
    multi_select, otp_input, phone_input, radio_group, range_slider, select, slider, switch,
    text_field, textarea,
};
use penoos_ui_reactive::Signal;
use penoos_ui_view::{Model, Renderer, Shared, Slot};

use super::{group, variant};

pub(super) fn render<R: Renderer>(id: &str, r: &Shared<R>) -> Option<R::Node> {
    let node = match id {
        "auto-form" => {
            let name = Signal::new(String::new());
            let age = Signal::new(String::new());
            let news = Signal::new(true);
            let plan = Signal::new("free".to_string());
            group(
                r,
                vec![variant(
                    r,
                    "Fields from typed descriptions",
                    auto_form(
                        r,
                        AutoFormProps::new(
                            "profile",
                            vec![
                                AutoField::text("name", "Name", Model::new(name)).required(),
                                AutoField::number("age", "Age", Model::new(age))
                                    .description("Whole years"),
                                AutoField::flag("news", "Subscribe to updates", Model::new(news)),
                                AutoField::choice(
                                    "plan",
                                    "Plan",
                                    Model::new(plan),
                                    &[("free", "Free"), ("pro", "Pro")],
                                ),
                            ],
                        )
                        .two_columns(),
                    ),
                )],
            )
        }
        "checkbox" => {
            let terms = Signal::new(false);
            let channels = Signal::new(false);
            group(
                r,
                vec![
                    variant(
                        r,
                        "Single",
                        checkbox(
                            r,
                            ToggleProps::new("terms", "Accept the terms", Model::new(terms))
                                .description("You must accept to continue."),
                        ),
                    ),
                    variant(
                        r,
                        "Group",
                        checkbox_group(
                            r,
                            "Channels",
                            vec![ToggleProps::new("email", "Email", Model::new(channels))],
                        ),
                    ),
                ],
            )
        }
        "chips" => {
            let tags = Signal::new(vec![
                "rust".to_string(),
                "wasm".to_string(),
                "a11y".to_string(),
            ]);
            group(
                r,
                vec![variant(
                    r,
                    "Removable, with overflow count",
                    chips(
                        r,
                        ChipsProps::new("Tags", Model::new(tags))
                            .max_visible(2)
                            .add_input("Add a tag", |_| {}),
                    ),
                )],
            )
        }
        "combobox" => {
            let fruit = Signal::new(String::new());
            group(
                r,
                vec![variant(
                    r,
                    "Filtered suggestions",
                    combobox(
                        r,
                        ComboboxProps::new("fruit", "Fruit", Model::new(fruit))
                            .options(&["Apple", "Apricot", "Banana", "Cherry"])
                            .placeholder("Type a fruit"),
                    ),
                )],
            )
        }
        "date-picker" => {
            let start = Signal::new("2026-06-01".to_string());
            group(
                r,
                vec![variant(
                    r,
                    "With a minimum date",
                    date_picker(
                        r,
                        DatePickerProps::new("start", "Start date", Model::new(start))
                            .min("2026-01-01"),
                    ),
                )],
            )
        }
        "dropzone" => group(
            r,
            vec![variant(
                r,
                "Images only, up to 2 MB",
                dropzone(
                    r,
                    DropzoneProps::new("Drop a photo here, or choose one")
                        .accept("image/*")
                        .max_bytes(2_000_000),
                ),
            )],
        ),
        "form" => {
            let name = Signal::new(String::new());
            let body = Slot::new(move |r| {
                text_field(
                    r,
                    TextFieldProps::new("form-name", "Name", Model::new(name)).required(),
                )
            });
            group(
                r,
                vec![variant(
                    r,
                    "Submit and validation",
                    form_with(r, FormProps::new(body).on_submit(|| {})),
                )],
            )
        }
        "label" => group(
            r,
            vec![
                variant(
                    r,
                    "Plain",
                    penoos_ui_components::label(r, "plain-name", "Display name"),
                ),
                variant(
                    r,
                    "Required",
                    label_required(r, "required-name", "Full name"),
                ),
            ],
        ),
        "multi-select" => {
            let languages = Signal::new(vec!["Rust".to_string()]);
            group(
                r,
                vec![variant(
                    r,
                    "Several values",
                    multi_select(
                        r,
                        MultiSelectProps::new("languages", "Languages", Model::new(languages))
                            .options(&["Rust", "Go", "TypeScript", "Zig"]),
                    ),
                )],
            )
        }
        "otp-input" => {
            let code = Signal::new(String::new());
            group(
                r,
                vec![variant(
                    r,
                    "Six digits",
                    otp_input(
                        r,
                        OtpInputProps::new(6, Model::new(code)).label("Verification code"),
                    ),
                )],
            )
        }
        "phone-input" => {
            let phone = Signal::new(String::new());
            group(
                r,
                vec![variant(
                    r,
                    "With help text",
                    phone_input(
                        r,
                        PhoneInputProps::new("phone", "Phone", Model::new(phone))
                            .description("Include the country code."),
                    ),
                )],
            )
        }
        "radio-group" => {
            let plan = Signal::new("free".to_string());
            group(
                r,
                vec![variant(
                    r,
                    "One option checked",
                    radio_group(
                        r,
                        RadioProps {
                            name: "plan".to_string(),
                            value: Model::new(plan),
                            options: vec![
                                RadioOption {
                                    value: "free".into(),
                                    label: "Free".into(),
                                    disabled: false,
                                },
                                RadioOption {
                                    value: "pro".into(),
                                    label: "Pro".into(),
                                    disabled: false,
                                },
                                RadioOption {
                                    value: "team".into(),
                                    label: "Team (soon)".into(),
                                    disabled: true,
                                },
                            ],
                            disabled: false,
                        },
                    ),
                )],
            )
        }
        "select" => {
            let country = Signal::new(String::new());
            group(
                r,
                vec![variant(
                    r,
                    "Placeholder and a disabled option",
                    select(
                        r,
                        SelectProps::new("country", "Country", Model::new(country))
                            .options(vec![
                                SelectOption::new("de", "Germany"),
                                SelectOption::new("ir", "Iran"),
                                SelectOption::new("jp", "Japan").disabled(),
                            ])
                            .placeholder("Choose a country"),
                    ),
                )],
            )
        }
        "slider" => {
            let volume = Signal::new(40.0);
            let low = Signal::new(20.0);
            let high = Signal::new(80.0);
            group(
                r,
                vec![
                    variant(
                        r,
                        "Single value, with labels",
                        slider(
                            r,
                            SliderProps::new("volume", "Volume", Model::new(volume))
                                .range(0.0, 100.0)
                                .step(5.0)
                                .value_labels(true),
                        ),
                    ),
                    variant(
                        r,
                        "Range",
                        range_slider(
                            r,
                            SliderProps::new("price", "Price", Model::new(low)).range(0.0, 100.0),
                            Model::new(high),
                        ),
                    ),
                ],
            )
        }
        "switch" => {
            let notify = Signal::new(true);
            group(
                r,
                vec![variant(
                    r,
                    "Takes effect at once",
                    switch(
                        r,
                        ToggleProps::new("notify", "Notifications", Model::new(notify)),
                    ),
                )],
            )
        }
        "text-field" => {
            let email = Signal::new(String::new());
            let search = Signal::new(String::new());
            group(
                r,
                vec![
                    variant(
                        r,
                        "Email, required",
                        text_field(
                            r,
                            TextFieldProps::new("email", "Email", Model::new(email))
                                .kind(InputKind::Email)
                                .required()
                                .description("We never share it."),
                        ),
                    ),
                    variant(
                        r,
                        "Search, with a prefix",
                        text_field(
                            r,
                            TextFieldProps::new("search", "Search", Model::new(search))
                                .kind(InputKind::Search)
                                .prefix("Find:")
                                .placeholder("Name or id"),
                        ),
                    ),
                ],
            )
        }
        "textarea" => {
            let bio = Signal::new(String::new());
            group(
                r,
                vec![variant(
                    r,
                    "Rows and a maximum length",
                    textarea(
                        r,
                        TextareaProps::new("bio", "Bio", Model::new(bio))
                            .rows(4)
                            .maxlength(200),
                    ),
                )],
            )
        }
        _ => return None,
    };
    Some(node)
}
