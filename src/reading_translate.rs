//! Reader-side email translation actions, banner UI, and per-message toggle button.

use super::*;
use crate::translate::{
    self, CachedTranslation, Offer, TranslatedMessage, ViewMode, detect, html as tr_html, provider,
};

impl Nimbra {
    /// Stable per-message key matching `mail_views::message_key`.
    pub(super) fn translation_key(&self, mail: &Mail, index: usize) -> String {
        let thread = self.original_thread(mail);
        let message_id = match index {
            0 => mail.header.message_id.as_str(),
            k => mail
                .earlier
                .get(k - 1)
                .map_or("", |e| e.header.message_id.as_str()),
        };
        crate::mail_views::message_key(&thread, message_id, index)
    }

    /// Replaces `Wanted::html` with translated HTML whenever a message is currently shown in
    /// translated or bilingual mode, and sets its per-slot `translate` revision so `MailViews`
    /// reloads only affected web views.
    pub(super) fn apply_translated_wanted(&self, wanted: &mut [crate::mail_views::Wanted<'_>]) {
        if self.translate.results.is_empty() {
            return;
        }
        let revision = self.translate.revision.max(1);
        for item in wanted {
            let base = item.key.strip_suffix(" history").unwrap_or(&item.key);
            if let Some(html) = self.translate.html_for(base) {
                item.html = std::borrow::Cow::Owned(html.to_string());
                item.translate = revision;
            }
        }
    }

    /// Runs local offline language detection for `mail` (latest message) when translation is
    /// enabled, and starts background translation automatically if auto-translate or
    /// always-translate applies.
    pub(super) fn prepare_translation(&mut self, mail: &Mail, cx: &mut Context<Self>) {
        if !self.translate.config.enabled || !mail.loaded {
            return;
        }
        let key = self.translation_key(mail, 0);
        if !self.translate.detected.contains_key(&key) {
            let sample = tr_html::sample_for_detection(
                &mail.subject,
                mail.html.as_deref(),
                self.latest_blocks(mail),
            );
            let found = detect::detect(&sample).map(str::to_string);
            self.translate.detected.insert(key.clone(), found);
        }
        let target = self.translate.effective_target();
        let detected = self.translate.detected.get(&key).and_then(|d| d.as_deref());
        let dismissed = self.translate.dismissed.contains(&key);
        if let Offer::Auto(_) =
            translate::offer_for(&self.translate.config, detected, &target, dismissed)
            && !self.translate.results.contains_key(&key)
            && !self.translate.in_flight.contains(&key)
            && !self.translate.auto_attempted.contains(&key)
        {
            self.translate.auto_attempted.insert(key);
            self.translate_message(mail.clone(), 0, true, cx);
        }
    }

    /// Ensures the currently selected loaded email in the main pane has been language-detected.
    pub(super) fn prepare_selected_translation(&mut self, cx: &mut Context<Self>) {
        if !self.translate.config.enabled {
            return;
        }
        let Some(mail) = self.mails.get(self.selected).filter(|m| m.loaded).cloned() else {
            return;
        };
        self.prepare_translation(&mail, cx);
    }

    /// Shortcut (`⇧T`), command palette, and More menu entry: translates the open thread's
    /// latest message or toggles between original and translation.
    pub(super) fn toggle_selected_translation(&mut self, cx: &mut Context<Self>) {
        let Some(mail) = self
            .mails
            .get(self.selected)
            .filter(|_| self.visible().contains(&self.selected))
            .cloned()
        else {
            return;
        };
        if !mail.loaded {
            self.notice = Some(t!("reading-still-loading"));
            cx.notify();
            return;
        }
        self.toggle_message_translation(mail, 0, cx);
    }

    /// Toggles translation for message `index` (`0` = latest, `k + 1` = `earlier[k]`): flips
    /// between original and translated if already translated, otherwise starts a translation.
    pub(super) fn toggle_message_translation(
        &mut self,
        mail: Mail,
        index: usize,
        cx: &mut Context<Self>,
    ) {
        let key = self.translation_key(&mail, index);
        if let Some(existing) = self.translate.results.get_mut(&key) {
            existing.showing = match existing.showing {
                ViewMode::Original => ViewMode::from_display(self.translate.config.display),
                ViewMode::Translated | ViewMode::Bilingual => ViewMode::Original,
            };
            self.translate.bump();
            cx.notify();
            return;
        }
        self.translate_message(mail, index, false, cx);
    }

    /// Switches an already-translated message between Translated-only and Bilingual modes.
    pub(super) fn toggle_translation_bilingual(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(existing) = self.translate.results.get_mut(key) {
            existing.showing = match existing.showing {
                ViewMode::Bilingual => ViewMode::Translated,
                ViewMode::Translated | ViewMode::Original => ViewMode::Bilingual,
            };
            self.translate.bump();
            cx.notify();
        }
    }

    /// Translates message `index` of `mail` off the main thread, using the encrypted local cache
    /// when available.
    pub(super) fn translate_message(
        &mut self,
        mail: Mail,
        index: usize,
        automatic: bool,
        cx: &mut Context<Self>,
    ) {
        if !self.translate.config.enabled {
            if !automatic {
                self.notice = Some(t!("translate-configure-first"));
                self.open_settings_on(Some(settings_window::Tab::Reading), None, cx);
                cx.notify();
            }
            return;
        }

        let key = self.translation_key(&mail, index);
        if self.translate.in_flight.contains(&key) {
            return;
        }

        let target_lang = self.translate.effective_target();
        let config = self.translate.config.clone();
        let (subject, html, blocks): (Option<String>, Option<String>, Vec<Block>) = match index {
            0 => (
                (!mail.subject.trim().is_empty()).then(|| mail.subject.to_string()),
                mail.html.clone(),
                self.latest_blocks(&mail).to_vec(),
            ),
            k => match mail.earlier.get(k - 1) {
                Some(earlier) => (None, earlier.html.clone(), earlier.blocks.clone()),
                None => return,
            },
        };

        // Ensure we have a detected source language code for banner copy.
        let detected_lang = self
            .translate
            .detected
            .get(&key)
            .cloned()
            .unwrap_or_else(|| {
                let sample = tr_html::sample_for_detection(
                    subject.as_deref().unwrap_or(""),
                    html.as_deref(),
                    &blocks,
                );
                let found = detect::detect(&sample).map(str::to_string);
                self.translate.detected.insert(key.clone(), found.clone());
                found
            });

        let body_segments = if let Some(raw_html) = html.as_deref() {
            tr_html::extract_html_segments(raw_html)
        } else {
            tr_html::extract_block_segments(&blocks)
        };

        if subject.is_none() && body_segments.is_empty() {
            if !automatic {
                self.notice = Some(t!("translate-nothing"));
                cx.notify();
            }
            return;
        }

        self.translate.errors.remove(&key);
        self.translate.dismissed.remove(&key);
        self.translate.in_flight.insert(key.clone());
        cx.notify();

        let showing = ViewMode::from_display(config.display);
        let task_key = key.clone();

        cx.spawn(async move |this, cx| {
            enum Outcome {
                Ready(TranslatedMessage),
                NotConfigured,
                Failed(String),
            }

            let outcome = cx
                .background_executor()
                .spawn(async move {
                    let secrets = match translate::config::load_secrets() {
                        Ok(s) => s,
                        Err(err) => return Outcome::Failed(err.to_string()),
                    };
                    if !config.is_configured(&secrets) {
                        return Outcome::NotConfigured;
                    }

                    let cache_id = translate::cache_key(
                        &config,
                        &target_lang,
                        subject.as_deref(),
                        &body_segments,
                    );

                    let (translated_subject, translated_segments) = if let Some(cached) =
                        translate::config::cache_get(&cache_id)
                        && cached.segments.len() == body_segments.len()
                    {
                        (cached.subject, cached.segments)
                    } else {
                        let mut payload = Vec::with_capacity(
                            body_segments.len() + usize::from(subject.is_some()),
                        );
                        if let Some(sub) = &subject {
                            payload.push(tr_html::clean_invisible(sub));
                        }
                        payload.extend(body_segments.iter().cloned());

                        let mut translated = match provider::translate_segments(
                            &config,
                            &secrets,
                            &target_lang,
                            &payload,
                        ) {
                            Ok(t) => t,
                            Err(err) => return Outcome::Failed(err.to_string()),
                        };

                        let sub = if subject.is_some() {
                            (!translated.is_empty()).then(|| translated.remove(0))
                        } else {
                            None
                        };
                        translate::config::cache_put(
                            cache_id,
                            CachedTranslation {
                                target_lang: target_lang.clone(),
                                subject: sub.clone(),
                                segments: translated.clone(),
                                used_at: 0,
                            },
                        );
                        (sub, translated)
                    };

                    let (html_translated, html_bilingual, blocks_translated, blocks_bilingual) =
                        if let Some(raw_html) = html.as_deref() {
                            let tr_h = tr_html::apply_html_translation(
                                raw_html,
                                &translated_segments,
                                false,
                            );
                            let bi_h = tr_html::apply_html_translation(
                                raw_html,
                                &translated_segments,
                                true,
                            );
                            let tr_b = crate::rich::from_html(&tr_h);
                            let bi_b = crate::rich::from_html(&bi_h);
                            (Some(tr_h), Some(bi_h), tr_b, bi_b)
                        } else {
                            let tr_b = tr_html::apply_block_translation(
                                &blocks,
                                &translated_segments,
                                false,
                            );
                            let bi_b = tr_html::apply_block_translation(
                                &blocks,
                                &translated_segments,
                                true,
                            );
                            (None, None, tr_b, bi_b)
                        };

                    Outcome::Ready(TranslatedMessage {
                        detected_lang,
                        target_lang,
                        subject: translated_subject,
                        html_translated,
                        html_bilingual,
                        blocks_translated,
                        blocks_bilingual,
                        showing,
                    })
                })
                .await;

            this.update(cx, |this, cx| {
                this.translate.in_flight.remove(&task_key);
                match outcome {
                    Outcome::Ready(msg) => {
                        this.translate.results.insert(task_key, msg);
                        this.translate.bump();
                    }
                    Outcome::NotConfigured => {
                        if !automatic {
                            this.notice = Some(t!("translate-configure-first"));
                            this.open_settings_on(Some(settings_window::Tab::Reading), None, cx);
                        }
                    }
                    Outcome::Failed(err) => {
                        if !automatic {
                            this.translate.errors.insert(task_key, err);
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Compact translation banner shown under the thread's subject/banners only when relevant
    /// (different language detected, translating, translated, or error). Returns `None` when
    /// the email already matches the user's language or translation is turned off.
    pub(super) fn translation_banner(
        &self,
        t: &Theme,
        mail: &Mail,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if !mail.loaded {
            return None;
        }
        let key = self.translation_key(mail, 0);
        let target_code = self.translate.effective_target();
        let target_name = detect::display_name(&target_code);

        // 1. Currently translating.
        if self.translate.in_flight.contains(&key) {
            return Some(
                div()
                    .flex()
                    .items_center()
                    .gap(dp(10.))
                    .px(dp(12.))
                    .py(dp(7.))
                    .rounded(dp(10.))
                    .bg(t.hover)
                    .border_1()
                    .border_color(t.border)
                    .child(icon("languages", 15., t.violet))
                    .child(div().flex_1().min_w(dp(0.)).child(meta(
                        t!("translate-working", target = &target_name),
                        t.text2,
                    ))),
            );
        }

        // 2. Last attempt failed.
        if let Some(error) = self.translate.errors.get(&key) {
            let retry_mail = mail.clone();
            let dismiss_key = key.clone();
            return Some(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(dp(8.))
                    .px(dp(12.))
                    .py(dp(7.))
                    .rounded(dp(10.))
                    .bg(t.hover)
                    .border_1()
                    .border_color(t.border)
                    .child(icon("languages", 15., t.text3))
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(120.))
                            .child(meta(error.clone(), t.text2)),
                    )
                    .child(
                        button(t, ButtonKind::Secondary, &t!("translate-retry"), None)
                            .id("translate-retry")
                            .press_soft()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.translate_message(retry_mail.clone(), 0, false, cx)
                            })),
                    )
                    .child(
                        button(t, ButtonKind::Ghost, &t!("translate-settings"), None)
                            .id("translate-open-settings")
                            .press_soft()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_settings_on(
                                    Some(settings_window::Tab::Reading),
                                    None,
                                    cx,
                                );
                            })),
                    )
                    .child(
                        icon_button(t, "x")
                            .id("translate-error-dismiss")
                            .press(t)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.translate.errors.remove(&dismiss_key);
                                cx.notify();
                            })),
                    ),
            );
        }

        // 3. Already translated (showing Translated, Bilingual, or temporarily back on Original).
        if let Some(result) = self.translate.results.get(&key) {
            let showing = result.showing;
            let source_code = result.detected_lang.clone();
            let res_target = detect::display_name(&result.target_lang);
            let label = match &source_code {
                Some(code) => {
                    let source_name = detect::display_name(code);
                    t!(
                        "translate-done-from",
                        source = &source_name,
                        target = &res_target
                    )
                }
                None => t!("translate-done", target = &res_target),
            };
            let show_always = source_code.as_deref().is_some_and(|code| {
                !self.translate.config.auto_translate && !self.translate.config.is_always(code)
            });
            let toggle_mail = mail.clone();
            let bilingual_key = key.clone();
            let always_code = source_code.clone();
            return Some(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(dp(8.))
                    .px(dp(12.))
                    .py(dp(7.))
                    .rounded(dp(10.))
                    .bg(t.hover)
                    .border_1()
                    .border_color(t.border)
                    .child(icon(
                        "languages",
                        15.,
                        if showing == ViewMode::Original {
                            t.text3
                        } else {
                            t.violet
                        },
                    ))
                    .child(div().flex_1().min_w(dp(120.)).child(meta(label, t.text2)))
                    .child(
                        button(
                            t,
                            ButtonKind::Secondary,
                            &if showing == ViewMode::Original {
                                t!("translate-show-translation")
                            } else {
                                t!("translate-show-original")
                            },
                            None,
                        )
                        .id("translate-toggle-view")
                        .press_soft()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_message_translation(toggle_mail.clone(), 0, cx)
                        })),
                    )
                    .when(showing != ViewMode::Original, |d| {
                        d.child(
                            button(
                                t,
                                ButtonKind::Ghost,
                                &if showing == ViewMode::Bilingual {
                                    t!("translate-mode-only")
                                } else {
                                    t!("translate-mode-bilingual")
                                },
                                None,
                            )
                            .id("translate-toggle-bilingual")
                            .press_soft()
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.toggle_translation_bilingual(&bilingual_key, cx)
                                },
                            )),
                        )
                    })
                    .when(show_always, |d| {
                        let code = always_code.clone().unwrap_or_default();
                        d.child(
                            button(t, ButtonKind::Ghost, &t!("translate-always"), None)
                                .id("translate-always-done")
                                .press_soft()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.translate.config.add_always(&code);
                                    this.translate.save_config();
                                    cx.notify();
                                })),
                        )
                    }),
            );
        }

        // 4. Offer prompt when offline detection sees a different language than the target.
        let detected = self.translate.detected.get(&key).and_then(|d| d.as_deref());
        let dismissed = self.translate.dismissed.contains(&key);
        let Offer::Prompt(lang_code) =
            translate::offer_for(&self.translate.config, detected, &target_code, dismissed)
        else {
            return None;
        };

        let source_name = detect::display_name(&lang_code);
        let run_mail = mail.clone();
        let always_mail = mail.clone();
        let always_code = lang_code.clone();
        let never_code = lang_code;
        let dismiss_key = key;

        Some(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(dp(8.))
                .px(dp(12.))
                .py(dp(7.))
                .rounded(dp(10.))
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .child(icon("languages", 15., t.text3))
                .child(div().flex_1().min_w(dp(120.)).child(meta(
                    t!("translate-detected", source = &source_name),
                    t.text2,
                )))
                .child(
                    button(
                        t,
                        ButtonKind::Secondary,
                        &t!("translate-to", target = &target_name),
                        None,
                    )
                    .id("translate-now")
                    .press_soft()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.translate_message(run_mail.clone(), 0, false, cx)
                    })),
                )
                .child(
                    button(t, ButtonKind::Ghost, &t!("translate-always"), None)
                        .id("translate-always-prompt")
                        .press_soft()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.translate.config.add_always(&always_code);
                            this.translate.save_config();
                            this.translate_message(always_mail.clone(), 0, false, cx);
                        })),
                )
                .child(
                    button(t, ButtonKind::Ghost, &t!("translate-never"), None)
                        .id("translate-never-prompt")
                        .press_soft()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.translate.config.add_never(&never_code);
                            this.translate.save_config();
                            cx.notify();
                        })),
                )
                .child(
                    icon_button(t, "x")
                        .id("translate-dismiss")
                        .press(t)
                        .tooltip(tip(t.dark, t!("actions-menu-dismiss"), ""))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.translate.dismissed.insert(dismiss_key.clone());
                            cx.notify();
                        })),
                ),
        )
    }

    /// Compact per-message translate icon button placed in each message's header toolbar beside
    /// Reply / Reply all / Forward / Text size.
    pub(super) fn translate_header_button(
        &self,
        t: &Theme,
        mail: &Mail,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let key = self.translation_key(mail, index);
        let active = self
            .translate
            .results
            .get(&key)
            .is_some_and(|r| r.showing != ViewMode::Original);
        let busy = self.translate.in_flight.contains(&key);
        let hint = if busy {
            t!("translate-working-short")
        } else if active {
            t!("translate-show-original")
        } else {
            t!("translate-message")
        };
        let keys = if index == 0 {
            crate::shortcuts::label("translate")
        } else {
            SharedString::default()
        };
        let click_mail = mail.clone();
        icon_button(t, "languages")
            .id(("message-translate", index))
            .press(t)
            .tooltip(tip(t.dark, hint, keys))
            .when(active || busy, |d| d.bg(t.selected))
            .on_click(cx.listener(move |this, _, _, cx| {
                // Do not fold the message header when clicking the translate button.
                cx.stop_propagation();
                this.toggle_message_translation(click_mail.clone(), index, cx);
            }))
    }
}
