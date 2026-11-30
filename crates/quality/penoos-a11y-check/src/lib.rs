//! WCAG 2.2 accessibility findings.

/// A rule result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wcag {
    /// 1.3.1 labels and landmarks.
    Wcag131,
    /// 2.4.7 visible focus.
    Wcag247,
    /// 2.4.11 focus not obscured.
    Wcag2411,
    /// 2.5.8 target size.
    Wcag258,
    /// 1.4.3 text contrast.
    Wcag143,
    /// 1.4.10 reflow.
    Wcag1410,
    /// 2.3.3 reduced motion.
    Wcag233,
}

impl Wcag {
    /// The WCAG success criterion code.
    pub fn code(self) -> &'static str {
        match self {
            Self::Wcag131 => "1.3.1",
            Self::Wcag247 => "2.4.7",
            Self::Wcag2411 => "2.4.11",
            Self::Wcag258 => "2.5.8",
            Self::Wcag143 => "1.4.3",
            Self::Wcag1410 => "1.4.10",
            Self::Wcag233 => "2.3.3",
        }
    }
}

/// One finding.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// The success criterion that failed.
    pub rule: Wcag,
    /// The element or part that failed.
    pub at: String,
    /// Why it failed.
    pub reason: String,
}

/// A platform-neutral element descriptor used by accessibility checks.
#[derive(Clone, Debug, Default)]
pub struct Element {
    /// Element tag or role name.
    pub tag: String,
    /// Element id.
    pub id: Option<String>,
    /// Ids named by aria-labelledby.
    pub labelled_by: Vec<String>,
    /// Accessible label text.
    pub label: Option<String>,
    /// ARIA role.
    pub role: Option<String>,
    /// Whether aria-hidden is set.
    pub aria_hidden: bool,
    /// Whether the element accepts input or activates.
    pub interactive: bool,
    /// Width in CSS pixels.
    pub width_px: f64,
    /// Height in CSS pixels.
    pub height_px: f64,
    /// Whether keyboard focus has a visible style.
    pub focus_visible: bool,
    /// Text/surface contrast.
    pub contrast: Option<f64>,
    /// Whether motion is disabled for reduced-motion preferences.
    pub motion_disabled: bool,
}

/// Checks names, target size, contrast and focus for a flat element list.
pub fn check(elements: &[Element]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let ids: Vec<&str> = elements.iter().filter_map(|e| e.id.as_deref()).collect();
    for element in elements {
        let tag = element.tag.as_str();
        if element.interactive && element.aria_hidden {
            findings.push(Finding {
                rule: Wcag::Wcag131,
                at: tag.to_owned(),
                reason: "interactive element is aria-hidden".into(),
            });
        }
        if element.interactive {
            let named = element.label.as_ref().is_some_and(|l| !l.is_empty())
                || !element.labelled_by.is_empty()
                    && element
                        .labelled_by
                        .iter()
                        .all(|id| ids.contains(&id.as_str()));
            if !named {
                findings.push(Finding {
                    rule: Wcag::Wcag131,
                    at: tag.to_owned(),
                    reason: "interactive element has no accessible name".into(),
                });
            }
            if element.width_px < 24.0 || element.height_px < 24.0 {
                findings.push(Finding {
                    rule: Wcag::Wcag258,
                    at: tag.to_owned(),
                    reason: "target is smaller than 24 by 24 CSS pixels".into(),
                });
            }
            if !element.focus_visible {
                findings.push(Finding {
                    rule: Wcag::Wcag247,
                    at: tag.to_owned(),
                    reason: "no visible keyboard focus style".into(),
                });
            }
        }
        if let Some(ratio) = element.contrast {
            if ratio < 4.5 {
                findings.push(Finding {
                    rule: Wcag::Wcag143,
                    at: tag.to_owned(),
                    reason: format!("text contrast is {:.2}:1, needs 4.5:1", ratio),
                });
            }
        }
    }
    findings
}

/// Checks contrast for a text/surface pair.
pub fn contrast(foreground: (u8, u8, u8), surface: (u8, u8, u8)) -> f64 {
    fn lum(c: (u8, u8, u8)) -> f64 {
        fn ch(v: u8) -> f64 {
            let c = v as f64 / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * ch(c.0) + 0.7152 * ch(c.1) + 0.0722 * ch(c.2)
    }
    let (l1, l2) = (lum(foreground), lum(surface));
    (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
}
