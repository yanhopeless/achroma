//! Unified Mozilla Fluent (.ftl) localization owned by Rust core so all 4 shells
//! share identical, zero-AI-flavor engineering copy.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use serde::{Deserialize, Serialize};
use unic_langid::LanguageIdentifier;

const ZH_CN_FTL: &str = include_str!("../../../locales/zh-CN/main.ftl");
const EN_US_FTL: &str = include_str!("../../../locales/en-US/main.ftl");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Locale {
    ZhCn,
    EnUs,
}

impl Locale {
    pub fn toggle(self) -> Self {
        match self {
            Self::ZhCn => Self::EnUs,
            Self::EnUs => Self::ZhCn,
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::EnUs => "en-US",
        }
    }
}

pub struct Localizer {
    locale: Locale,
    bundle: FluentBundle<FluentResource>,
}

impl Localizer {
    pub fn new(locale: Locale) -> Self {
        let lang_id: LanguageIdentifier = locale.tag().parse().expect("valid static lang id");
        let mut bundle = FluentBundle::new(vec![lang_id]);
        // Disable Unicode bidi isolation marks so CLI/UI tests match clean plain text.
        bundle.set_use_isolating(false);
        let source = match locale {
            Locale::ZhCn => ZH_CN_FTL,
            Locale::EnUs => EN_US_FTL,
        };
        let res = FluentResource::try_new(source.to_owned()).expect("valid bundled FTL");
        bundle.add_resource(res).expect("unique FTL messages");
        Self { locale, bundle }
    }

    pub fn locale(&self) -> Locale {
        self.locale
    }

    pub fn text(&self, id: &str) -> String {
        self.text_with_args(id, &[])
    }

    pub fn text_with_args(&self, id: &str, pairs: &[(&str, FluentValue<'_>)]) -> String {
        let Some(msg) = self.bundle.get_message(id) else {
            return id.to_owned();
        };
        let Some(pattern) = msg.value() else {
            return id.to_owned();
        };
        let mut errors = Vec::new();
        if pairs.is_empty() {
            self.bundle
                .format_pattern(pattern, None, &mut errors)
                .into_owned()
        } else {
            let mut args = FluentArgs::new();
            for (k, v) in pairs {
                args.set(*k, v.clone());
            }
            self.bundle
                .format_pattern(pattern, Some(&args), &mut errors)
                .into_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_bilingual_engineering_copy_without_placeholders() {
        let zh = Localizer::new(Locale::ZhCn);
        let en = Localizer::new(Locale::EnUs);
        assert_eq!(zh.text("nav-display"), "显示器");
        assert_eq!(en.text("nav-display"), "Display");

        let cool = zh.text_with_args(
            "hud-hint-cool",
            &[
                ("current", FluentValue::from(6840)),
                ("target", FluentValue::from(6500)),
            ],
        );
        assert!(cool.contains("6840 K"));
        assert!(cool.contains("6500 K"));
    }
}
