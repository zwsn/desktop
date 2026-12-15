//! Settings › Reading › Translation: opt-in email translation provider, target language,
//! display mode, auto-translate, and per-language always/never lists.

use super::*;
use crate::i18n::Language;
use crate::translate::{
    DisplayMode, OpenAiPreset, Provider, config as tr_config, detect, provider,
};

impl SettingsWindow {
    /// Ensures the translation text inputs match the current configuration and that secrets are
    /// loaded lazily off the main thread once translation is enabled.
    fn sync_translation_fields(&mut self, cx: &mut Context<Self>) {
        let cfg = self.owner.read(cx).translate.config.clone();
        if cfg.enabled && !self.tr_secrets_loaded && !self.tr_secrets_loading {
            self.tr_secrets_loading = true;
            cx.spawn(async move |this, cx| {
                let loaded = cx
                    .background_executor()
                    .spawn(async { tr_config::load_secrets().unwrap_or_default() })
                    .await;
                this.update(cx, |this, cx| {
                    this.tr_secrets_loading = false;
                    this.tr_secrets_loaded = true;
                    let mut changed = false;
                    if this.tr_secrets.openai_api_key.is_empty()
                        && !loaded.openai_api_key.is_empty()
                    {
                        this.tr_secrets.openai_api_key = loaded.openai_api_key;
                        changed = true;
                    }
                    if this.tr_secrets.deepl_api_key.is_empty() && !loaded.deepl_api_key.is_empty()
                    {
                        this.tr_secrets.deepl_api_key = loaded.deepl_api_key;
                        changed = true;
                    }
                    if changed {
                        this.tr_synced = false;
                    }
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        if self.tr_synced {
            return;
        }
        self.tr_synced = true;
        let url = cfg.openai_base_url.clone();
        let model = cfg.openai_model.clone();
        let key = match cfg.provider {
            Provider::OpenAi => self.tr_secrets.openai_api_key.clone(),
            Provider::DeepL => self.tr_secrets.deepl_api_key.clone(),
        };
        let key_placeholder = match cfg.provider {
            Provider::OpenAi if cfg.is_local_openai() => t!("settings-translate-key-optional"),
            Provider::OpenAi => t!("settings-translate-key-openai"),
            Provider::DeepL => t!("settings-translate-key-deepl"),
        };
        self.tr_base_url
            .update(cx, |input, cx| input.set(url, usize::MAX, cx));
        self.tr_model
            .update(cx, |input, cx| input.set(model, usize::MAX, cx));
        self.tr_api_key.update(cx, |input, cx| {
            input.set_placeholder(&key_placeholder, cx);
            input.set(key, usize::MAX, cx);
        });
    }

    pub(super) fn tr_base_url_changed(&mut self, cx: &mut Context<Self>) {
        let value = self.tr_base_url.read(cx).text();
        let mut is_local = false;
        self.owner.update(cx, |n, cx| {
            if n.translate.config.openai_base_url == value {
                return;
            }
            n.translate.config.openai_base_url = value;
            if !matches!(
                n.translate.config.preset.defaults(),
                Some((url, model))
                    if url == n.translate.config.openai_base_url
                        && model == n.translate.config.openai_model
            ) {
                n.translate.config.preset = OpenAiPreset::Custom;
            }
            is_local = n.translate.config.is_local_openai();
            n.translate.save_config();
            cx.notify();
        });
        let placeholder = if is_local {
            t!("settings-translate-key-optional")
        } else {
            t!("settings-translate-key-openai")
        };
        self.tr_api_key
            .update(cx, |input, cx| input.set_placeholder(&placeholder, cx));
        self.tr_test = None;
    }

    pub(super) fn tr_model_changed(&mut self, cx: &mut Context<Self>) {
        let value = self.tr_model.read(cx).text();
        self.owner.update(cx, |n, cx| {
            if n.translate.config.openai_model == value {
                return;
            }
            n.translate.config.openai_model = value;
            if !matches!(
                n.translate.config.preset.defaults(),
                Some((url, model))
                    if url == n.translate.config.openai_base_url
                        && model == n.translate.config.openai_model
            ) {
                n.translate.config.preset = OpenAiPreset::Custom;
            }
            n.translate.save_config();
            cx.notify();
        });
        self.tr_test = None;
    }

    pub(super) fn tr_api_key_changed(&mut self, cx: &mut Context<Self>) {
        let value = self.tr_api_key.read(cx).text();
        let provider = self.owner.read(cx).translate.config.provider;
        match provider {
            Provider::OpenAi => {
                if self.tr_secrets.openai_api_key == value {
                    return;
                }
                self.tr_secrets.openai_api_key = value;
            }
            Provider::DeepL => {
                if self.tr_secrets.deepl_api_key == value {
                    return;
                }
                self.tr_secrets.deepl_api_key = value;
            }
        }
        self.tr_test = None;
        let to_save = self.tr_secrets.clone();
        cx.background_executor()
            .spawn(async move {
                let _ = tr_config::save_secrets(to_save);
            })
            .detach();
    }

    fn test_translation(&mut self, cx: &mut Context<Self>) {
        if self.tr_testing {
            return;
        }
        self.tr_testing = true;
        self.tr_test = None;
        cx.notify();
        let cfg = self.owner.read(cx).translate.config.clone();
        let secrets = self.tr_secrets.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _ = tr_config::save_secrets(secrets.clone());
                    provider::test_connection(&cfg, &secrets).map_err(|e| e.to_string())
                })
                .await;
            this.update(cx, |this, cx| {
                this.tr_testing = false;
                this.tr_test = Some(result);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn clear_translation_cache(&mut self, cx: &mut Context<Self>) {
        self.owner.update(cx, |n, cx| {
            n.translate.clear_runtime();
            n.notice = Some(t!("settings-translate-cache-cleared"));
            cx.notify();
        });
        cx.background_executor()
            .spawn(async {
                tr_config::clear_cache();
            })
            .detach();
    }

    /// Settings › Reading › Translation groups.
    pub(super) fn translation_section(
        &mut self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        self.sync_translation_fields(cx);
        let cfg = self.owner.read(cx).translate.config.clone();
        let enabled = cfg.enabled;

        let enable_row = row(
            t,
            &t!("settings-translate-enable"),
            &t!("settings-translate-enable-detail"),
            switch(t, enabled)
                .id("translate-enable")
                .stop(self.stops.get("translate-enable", cx).round(10.5), t)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.owner.update(cx, |n, cx| {
                        n.translate.config.enabled = !n.translate.config.enabled;
                        n.translate.save_config();
                        if n.translate.config.enabled {
                            n.prepare_selected_translation(cx);
                        } else {
                            n.translate.clear_runtime();
                        }
                        cx.notify();
                    });
                    this.tr_synced = false;
                    cx.notify();
                })),
        );

        let title = t!("settings-translate");
        if !enabled {
            return vec![group(t, Some(&title), vec![enable_row])];
        }

        // Target language dropdown: "System language (<current>)" followed by Language::ALL.
        let system_label = t!(
            "settings-translate-target-system",
            lang = crate::i18n::language().label()
        );
        let mut lang_labels: Vec<String> = Vec::with_capacity(1 + Language::ALL.len());
        lang_labels.push(system_label.to_string());
        for lang in Language::ALL {
            lang_labels.push(lang.label().to_string());
        }
        let lang_refs: Vec<&str> = lang_labels.iter().map(String::as_str).collect();
        let selected_lang = if cfg.target_lang.trim().is_empty() {
            0
        } else {
            Language::ALL
                .iter()
                .position(|l| l.id() == cfg.target_lang)
                .map_or(0, |i| i + 1)
        };
        let target_row = row(
            t,
            &t!("settings-translate-target"),
            &t!("settings-translate-target-detail"),
            self.choice_list(
                t,
                "translate-target",
                &lang_refs,
                selected_lang,
                cx,
                |this, i, cx| {
                    let chosen = if i == 0 {
                        String::new()
                    } else {
                        Language::ALL[i - 1].id().to_string()
                    };
                    this.owner.update(cx, |n, cx| {
                        n.translate.config.target_lang = chosen;
                        n.translate.clear_runtime();
                        n.translate.save_config();
                        n.prepare_selected_translation(cx);
                        cx.notify();
                    });
                },
            ),
        );

        let display_label = t!("settings-translate-display");
        let display_opts = [
            t!("settings-translate-display-only"),
            t!("settings-translate-display-bilingual"),
        ];
        let display_refs: Vec<&str> = display_opts.iter().map(|s| s.as_ref()).collect();
        let display_row = row(
            t,
            &display_label,
            &t!("settings-translate-display-detail"),
            self.choice_with(
                t,
                "translate-display",
                &display_label,
                &display_refs,
                match cfg.display {
                    DisplayMode::Translated => 0,
                    DisplayMode::Bilingual => 1,
                },
                cx,
                |this, i, cx| {
                    let mode = if i == 0 {
                        DisplayMode::Translated
                    } else {
                        DisplayMode::Bilingual
                    };
                    this.owner.update(cx, |n, cx| {
                        n.translate.config.display = mode;
                        n.translate.save_config();
                        cx.notify();
                    });
                },
            ),
        );

        let auto_row = row(
            t,
            &t!("settings-translate-auto"),
            &t!("settings-translate-auto-detail"),
            switch(t, cfg.auto_translate)
                .id("translate-auto")
                .stop(self.stops.get("translate-auto", cx).round(10.5), t)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.owner.update(cx, |n, cx| {
                        n.translate.config.auto_translate = !n.translate.config.auto_translate;
                        n.translate.auto_attempted.clear();
                        n.translate.save_config();
                        if n.translate.config.auto_translate {
                            n.prepare_selected_translation(cx);
                        }
                        cx.notify();
                    });
                })),
        );

        let provider_label = t!("settings-translate-provider");
        let provider_opts = [
            t!("settings-translate-provider-openai"),
            t!("settings-translate-provider-deepl"),
        ];
        let provider_refs: Vec<&str> = provider_opts.iter().map(|s| s.as_ref()).collect();
        let provider_row = row(
            t,
            &provider_label,
            &t!("settings-translate-provider-detail"),
            self.choice_with(
                t,
                "translate-provider",
                &provider_label,
                &provider_refs,
                match cfg.provider {
                    Provider::OpenAi => 0,
                    Provider::DeepL => 1,
                },
                cx,
                |this, i, cx| {
                    let next = if i == 0 {
                        Provider::OpenAi
                    } else {
                        Provider::DeepL
                    };
                    this.owner.update(cx, |n, cx| {
                        n.translate.config.provider = next;
                        n.translate.clear_runtime();
                        n.translate.save_config();
                        cx.notify();
                    });
                    this.tr_synced = false;
                    this.tr_test = None;
                    cx.notify();
                },
            ),
        );

        let mut rows = vec![enable_row, target_row, display_row, auto_row, provider_row];

        let input_box = |field: &Entity<TextInput>, cx: &App| {
            let focus = field.read(cx).focus_handle(cx);
            div()
                .relative()
                .flex()
                .items_center()
                .w(dp(240.))
                .min_w(dp(0.))
                .flex_shrink(1.)
                .h(dp(34.))
                .px(dp(12.))
                .rounded(dp(9.))
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .child(div().w_full().child(field.clone()))
                .child(self.stops.reveal_for(&focus))
        };

        match cfg.provider {
            Provider::OpenAi => {
                let preset_label = t!("settings-translate-preset");
                let preset_opts = [
                    t!("settings-translate-preset-openai"),
                    t!("settings-translate-preset-deepseek"),
                    t!("settings-translate-preset-ollama"),
                    t!("settings-translate-preset-custom"),
                ];
                let preset_refs: Vec<&str> = preset_opts.iter().map(|s| s.as_ref()).collect();
                let preset_idx = OpenAiPreset::ALL
                    .iter()
                    .position(|p| *p == cfg.preset)
                    .unwrap_or(3);
                rows.push(row(
                    t,
                    &preset_label,
                    "",
                    self.choice_with(
                        t,
                        "translate-preset",
                        &preset_label,
                        &preset_refs,
                        preset_idx,
                        cx,
                        |this, i, cx| {
                            let preset = OpenAiPreset::ALL[i];
                            this.owner.update(cx, |n, cx| {
                                n.translate.config.apply_preset(preset);
                                n.translate.clear_runtime();
                                n.translate.save_config();
                                cx.notify();
                            });
                            this.tr_synced = false;
                            this.tr_test = None;
                            cx.notify();
                        },
                    ),
                ));
                rows.push(row(
                    t,
                    &t!("settings-translate-base-url"),
                    "",
                    input_box(&self.tr_base_url, cx),
                ));
                rows.push(row(
                    t,
                    &t!("settings-translate-model"),
                    "",
                    input_box(&self.tr_model, cx),
                ));
                rows.push(row(
                    t,
                    &t!("settings-translate-api-key"),
                    &if cfg.is_local_openai() {
                        t!("settings-translate-api-key-local")
                    } else {
                        t!("settings-translate-api-key-detail")
                    },
                    input_box(&self.tr_api_key, cx),
                ));
            }
            Provider::DeepL => {
                let plan_label = t!("settings-translate-deepl-plan");
                let plan_opts = [
                    t!("settings-translate-deepl-free"),
                    t!("settings-translate-deepl-pro"),
                ];
                let plan_refs: Vec<&str> = plan_opts.iter().map(|s| s.as_ref()).collect();
                rows.push(row(
                    t,
                    &plan_label,
                    "",
                    self.choice_with(
                        t,
                        "translate-deepl-plan",
                        &plan_label,
                        &plan_refs,
                        usize::from(cfg.deepl_pro),
                        cx,
                        |this, i, cx| {
                            this.owner.update(cx, |n, cx| {
                                n.translate.config.deepl_pro = i == 1;
                                n.translate.save_config();
                                cx.notify();
                            });
                            this.tr_test = None;
                        },
                    ),
                ));
                rows.push(row(
                    t,
                    &t!("settings-translate-api-key"),
                    &t!("settings-translate-api-key-detail"),
                    input_box(&self.tr_api_key, cx),
                ));
            }
        }

        // Test connection + Clear cache row.
        let test_detail = if self.tr_testing {
            t!("settings-translate-testing")
        } else {
            match &self.tr_test {
                Some(Ok(sample)) => t!("settings-translate-test-ok", sample = sample),
                Some(Err(err)) => SharedString::from(err.clone()),
                None => t!("settings-translate-test-detail"),
            }
        };
        let test_btn = button(
            t,
            ButtonKind::Secondary,
            &if self.tr_testing {
                t!("settings-translate-testing-button")
            } else {
                t!("settings-translate-test")
            },
            None,
        )
        .id("translate-test")
        .stop(self.stops.get("translate-test", cx), t)
        .press_soft()
        .on_click(cx.listener(|this, _, _, cx| this.test_translation(cx)));
        let clear_btn = button(
            t,
            ButtonKind::Ghost,
            &t!("settings-translate-clear-cache"),
            None,
        )
        .id("translate-clear-cache")
        .stop(self.stops.get("translate-clear-cache", cx), t)
        .press_soft()
        .on_click(cx.listener(|this, _, _, cx| this.clear_translation_cache(cx)));

        rows.push(row(
            t,
            &t!("settings-translate-connection"),
            &test_detail,
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(8.))
                .child(clear_btn)
                .child(test_btn),
        ));

        let mut out = vec![group(t, Some(&title), rows)];

        // Always-translate language list (when non-empty).
        if !cfg.always_translate.is_empty() {
            let list_rows: Vec<AnyElement> = cfg
                .always_translate
                .iter()
                .enumerate()
                .map(|(i, code)| {
                    let remove_code = code.clone();
                    row(
                        t,
                        &detect::display_name(code),
                        code,
                        button(
                            t,
                            ButtonKind::Secondary,
                            &t!("settings-images-from-remove"),
                            None,
                        )
                        .id(("translate-always-remove", i))
                        .stop(self.stops.get(("translate-always-remove", i), cx), t)
                        .press_soft()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.owner.update(cx, |n, cx| {
                                n.translate.config.remove_always(&remove_code);
                                n.translate.save_config();
                                cx.notify();
                            });
                        })),
                    )
                })
                .collect();
            out.push(group(
                t,
                Some(&t!("settings-translate-always-list")),
                list_rows,
            ));
        }

        // Never-translate language list (when non-empty).
        if !cfg.never_translate.is_empty() {
            let list_rows: Vec<AnyElement> = cfg
                .never_translate
                .iter()
                .enumerate()
                .map(|(i, code)| {
                    let remove_code = code.clone();
                    row(
                        t,
                        &detect::display_name(code),
                        code,
                        button(
                            t,
                            ButtonKind::Secondary,
                            &t!("settings-images-from-remove"),
                            None,
                        )
                        .id(("translate-never-remove", i))
                        .stop(self.stops.get(("translate-never-remove", i), cx), t)
                        .press_soft()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.owner.update(cx, |n, cx| {
                                n.translate.config.remove_never(&remove_code);
                                n.translate.save_config();
                                cx.notify();
                            });
                        })),
                    )
                })
                .collect();
            out.push(group(
                t,
                Some(&t!("settings-translate-never-list")),
                list_rows,
            ));
        }

        out
    }
}
