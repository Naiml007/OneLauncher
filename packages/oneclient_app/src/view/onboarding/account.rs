use freya::prelude::*;
use freya::query::MutationStateData;
use oneclient_auth::MinecraftAccount;

use crate::components::{Avatar, Button, Icon, IconType, TextInput, use_microsoft_login};
use crate::hooks::{
    AddOfflineAccountKeys, mutation_is_running, try_default_account, use_add_offline_account,
    use_current_account,
};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, text_size};
use crate::view::onboarding::{
    onboarding_illustration, onboarding_nav, onboarding_page, step_heading,
};

#[derive(PartialEq)]
pub struct OnboardingAccount;

impl Component for OnboardingAccount {
    fn render(&self) -> impl IntoElement {
        let account_query = use_current_account();
        let msa = use_microsoft_login();
        let add_offline = use_add_offline_account();
        let mut show_offline = use_state(|| false);
        let mut offline_username = use_state(String::new);

        let account = try_default_account(&account_query);
        let has_account = account.is_some();

        let content = rect()
            .vertical()
            .width(Size::fill())
            .spacing(24.)
            .child(step_heading(
                t("oneclient.onboarding.account.title"),
                t("oneclient.onboarding.account.subtitle"),
            ))
            .child(match &account {
                Some(account) => account_preview(account).into_element(),
                None => {
                    let start = msa.clone();
                    let add_offline = add_offline.clone();
                    let username = offline_username;
                    let offline_error = match &*add_offline.read().state() {
                        MutationStateData::Settled { res: Err(err), .. }
                        | MutationStateData::Loading {
                            res: Some(Err(err)),
                        } => Some(err.to_string()),
                        _ => None,
                    };
                    sign_in_card(
                        msa.pending,
                        msa.error.clone(),
                        mutation_is_running(&add_offline),
                        offline_error,
                        *show_offline.read(),
                        offline_username,
                        move |_| start.start(),
                        move |_| show_offline.set(true),
                        move |_| {
                            let name = username.peek().trim().to_string();
                            if !name.is_empty() {
                                add_offline.mutate(AddOfflineAccountKeys { username: name });
                            }
                        },
                        move |_| {
                            show_offline.set(false);
                            offline_username.set(String::new());
                        },
                    )
                    .into_element()
                }
            })
            .into_element();

        let page = onboarding_page(
            onboarding_illustration(IconType::OnboardingAccount),
            content,
            onboarding_nav(
                Some(Route::OnboardingLanguage {}),
                Route::OnboardingBundlePicker {},
                has_account,
            ),
        );

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .child(page)
            .maybe_child(msa.popup())
    }
}

fn account_preview(account: &MinecraftAccount) -> impl IntoElement {
    rect()
        .horizontal()
        .width(Size::fill())
        .spacing(24.)
        .child(
            rect()
                .horizontal()
                .spacing(12.)
                .cross_align(Alignment::Center)
                .child(
                    Avatar::new(account.id.to_string())
                        .width(Size::px(48.))
                        .height(Size::px(48.)),
                )
                .child(
                    rect()
                        .vertical()
                        .spacing(4.)
                        .child(
                            label()
                                .text(account.username.clone())
                                .font_size(text_size(16.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            label()
                                .text(account.id.to_string())
                                .font_size(text_size(12.))
                                .color(colors::fg_secondary()),
                        ),
                ),
        )
        .into_element()
}

fn sign_in_card(
    microsoft_pending: bool,
    microsoft_error: Option<String>,
    offline_pending: bool,
    offline_error: Option<String>,
    show_offline: bool,
    username: State<String>,
    on_add_microsoft: impl FnMut(Event<PressEventData>) + 'static,
    on_open_offline: impl FnMut(Event<PressEventData>) + 'static,
    on_add_offline: impl FnMut(Event<PressEventData>) + 'static,
    on_cancel_offline: impl FnMut(Event<PressEventData>) + 'static,
) -> impl IntoElement {
    rect()
        .vertical()
        .spacing(12.)
        .cross_align(Alignment::Start)
        .child(
            Button::new()
                .primary()
                .large()
                .enabled(!microsoft_pending)
                .on_press(on_add_microsoft)
                .child(Icon::new(IconType::Globe01).size(16.))
                .text(if microsoft_pending {
                    t("oneclient.onboarding.account.signing_in")
                } else {
                    t("oneclient.onboarding.account.add")
                }),
        )
        .maybe_child(microsoft_error.map(|message| {
            rect()
                .horizontal()
                .cross_align(Alignment::Center)
                .spacing(6.)
                .child(
                    Icon::new(IconType::AlertTriangle)
                        .size(13.)
                        .color(colors::danger()),
                )
                .child(
                    label()
                        .text(message)
                        .font_size(text_size(12.))
                        .color(colors::danger()),
                )
                .into_element()
        }))
        .child(
            Button::new()
                .secondary()
                .large()
                .enabled(!offline_pending)
                .on_press(on_open_offline)
                .child(Icon::new(IconType::Plus).size(16.))
                .text(t("oneclient.onboarding.account.offline")),
        )
        .maybe(show_offline, |el| {
            el.child(
                rect()
                    .vertical()
                    .width(Size::fill())
                    .spacing(8.)
                    .child(TextInput::new(username).placeholder(t(
                        "oneclient.settings.accounts.offline.username_placeholder",
                    )))
                    .maybe_child(offline_error.map(|message| {
                        label()
                            .text(message)
                            .font_size(text_size(12.))
                            .color(colors::danger())
                            .into_element()
                    }))
                    .child(
                        rect()
                            .horizontal()
                            .spacing(8.)
                            .child(
                                Button::new()
                                    .primary()
                                    .enabled(!offline_pending)
                                    .on_press(on_add_offline)
                                    .text(if offline_pending {
                                        t("oneclient.onboarding.account.adding_offline")
                                    } else {
                                        t("oneclient.settings.accounts.offline.confirm")
                                    }),
                            )
                            .child(
                                Button::new()
                                    .ghost()
                                    .on_press(on_cancel_offline)
                                    .text(t("oneclient.common.cancel")),
                            ),
                    ),
            )
        })
        .into_element()
}
