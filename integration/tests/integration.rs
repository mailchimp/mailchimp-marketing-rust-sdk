//! Integration tests for the mailchimp_marketing crate.
//!
//! These tests depend on the packaged crate (see ../run.sh) and make real
//! requests to https://api.mailchimp.com. The steps run in order because later
//! steps use IDs from earlier ones, and the test cleans up the member and
//! contact it creates.

use std::collections::HashMap;
use std::future::Future;
use std::time::{SystemTime, UNIX_EPOCH};

use mailchimp_marketing::prelude::*;

type StepResult = Result<(), String>;

const TOKEN_VAR: &str = "MAILCHIMP_MARKETING_INTEGRATION_TEST_TOKEN";
const EMAIL_VAR: &str = "MAILCHIMP_MARKETING_INTEGRATION_TEST_EMAIL";

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// Tag each run's addresses so parallel or repeated runs never collide.
fn run_id() -> String {
    match env("GITHUB_RUN_ID") {
        Some(id) => format!("{}-{}", id, env("GITHUB_RUN_ATTEMPT").unwrap_or_else(|| "1".into())),
        None => SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is before 1970")
            .as_millis()
            .to_string(),
    }
}

fn split_email(email: &str) -> (&str, &str) {
    email.split_once('@').unwrap_or((email, ""))
}

fn tagged_email(base_email: &str, tag: &str, run_id: &str) -> String {
    let (local, domain) = split_email(base_email);
    format!("{local}+rust-{tag}-{run_id}@{domain}").to_lowercase()
}

fn subscriber_hash(email: &str) -> String {
    format!("{:x}", md5::compute(email.to_lowercase()))
}

fn check(condition: bool, message: impl Into<String>) -> StepResult {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn api<T>(result: Result<T, ApiError>) -> Result<T, String> {
    result.map_err(|error| error.to_string())
}

/// Runs one named step and prints its outcome, like a test runner would.
async fn step<F: Future<Output = StepResult>>(name: &str, future: F) -> StepResult {
    match future.await {
        Ok(()) => {
            println!("ok - {name}");
            Ok(())
        }
        Err(message) => {
            println!("not ok - {name}: {message}");
            Err(format!("{name}: {message}"))
        }
    }
}

#[derive(Default)]
struct State {
    // An audience's ID is the same as its list's ID.
    list_id: String,
    contact_id: Option<String>,
    member_created: bool,
    member_deleted: bool,
    contact_forgotten: bool,
}

#[tokio::test]
async fn mailchimp_marketing_api() {
    let (token, base_email) = match (env(TOKEN_VAR), env(EMAIL_VAR)) {
        (Some(token), Some(email)) => (token, email),
        _ => panic!("{TOKEN_VAR} and {EMAIL_VAR} must be set"),
    };

    let client = MailchimpClient::new(ClientConfig {
        token: Some(token),
        ..Default::default()
    })
    .expect("building the client failed");

    let run_id = run_id();
    let member_email = tagged_email(&base_email, "member", &run_id);
    let contact_email = tagged_email(&base_email, "contact", &run_id);
    println!("Member: {member_email}");
    println!("Contact: {contact_email}");

    let mut state = State::default();
    let result = run_steps(&client, &base_email, &member_email, &contact_email, &mut state).await;

    // If a step fails partway through, still remove what this run created.
    if let Some(contact_id) = &state.contact_id {
        if !state.contact_forgotten {
            if let Err(error) = client
                .audiences
                .post_audiences_contacts_actions_forget(&state.list_id, contact_id, None)
                .await
            {
                eprintln!("Cleanup: forgetting the contact failed: {error}");
            }
        }
    }
    if state.member_created && !state.member_deleted {
        if let Err(error) = client
            .lists
            .create_member_action_delete_permanent(&state.list_id, &subscriber_hash(&member_email), None)
            .await
        {
            eprintln!("Cleanup: deleting the member failed: {error}");
        }
    }

    if let Err(message) = result {
        panic!("{message}");
    }
}

/// Later steps depend on earlier ones, so this stops at the first failure.
async fn run_steps(
    client: &MailchimpClient,
    base_email: &str,
    member_email: &str,
    contact_email: &str,
    state: &mut State,
) -> StepResult {
    step("GET /3.0/ping", async {
        let response = api(client.ping.list(None).await)?;
        check(
            response.health_status.is_some_and(|status| !status.is_empty()),
            "ping returned no health_status",
        )
    })
    .await?;

    step("GET /3.0/lists, creating a list if there are none", async {
        let page = api(
            client
                .lists
                .list(
                    &ListsListQueryRequest {
                        count: Some(1),
                        ..Default::default()
                    },
                    None,
                )
                .await,
        )?;
        if let Some(id) = page.lists.first().and_then(|list| list.id.clone()) {
            if !id.is_empty() {
                state.list_id = id;
                return Ok(());
            }
        }

        let (local, domain) = split_email(base_email);
        let created = api(
            client
                .lists
                .create(
                    &CreateListsRequest {
                        name: "SDK integration tests".into(),
                        contact: CreateListsRequestContact {
                            company: "Mailchimp".into(),
                            address1: "405 N Angier Ave NE".into(),
                            city: "Atlanta".into(),
                            state: Some("GA".into()),
                            zip: Some("30308".into()),
                            country: "US".into(),
                            ..Default::default()
                        },
                        permission_reminder:
                            "You are receiving this because this address is used for SDK integration tests."
                                .into(),
                        campaign_defaults: CreateListsRequestCampaignDefaults {
                            from_name: "Mailchimp SDK integration tests".into(),
                            from_email: format!("{local}@{domain}"),
                            subject: "SDK integration tests".into(),
                            language: "en".into(),
                        },
                        email_type_option: false,
                        ..Default::default()
                    },
                    None,
                )
                .await,
        )?;
        match created.id {
            Some(id) if !id.is_empty() => {
                state.list_id = id;
                Ok(())
            }
            _ => Err("creating a list returned no id".into()),
        }
    })
    .await?;

    step("GET /3.0/lists/{list_id}", async {
        let list = api(
            client
                .lists
                .get(&state.list_id, &ListsGetQueryRequest::default(), None)
                .await,
        )?;
        check(
            list.id.as_deref() == Some(state.list_id.as_str()),
            format!("id = {:?}, want {:?}", list.id, state.list_id),
        )
    })
    .await?;

    step("POST /3.0/lists/{list_id}/members", async {
        let request = CreateMemberListsRequest::builder()
            .email_address(member_email)
            .status(CreateMemberListsRequestStatus::Subscribed)
            .build()
            .map_err(|error| error.to_string())?;
        let member = api(client.lists.create_member(&state.list_id, &request, None).await)?;
        state.member_created = true;
        let email = member.email_address.unwrap_or_default().to_lowercase();
        check(email == member_email, format!("email_address = {email:?}, want {member_email:?}"))?;
        check(
            member.status == Some(ListMembersStatus::Subscribed),
            format!("status = {:?}, want Subscribed", member.status),
        )
    })
    .await?;

    step("POST /3.0/audiences/{audience_id}/contacts", async {
        let contact = api(
            client
                .audiences
                .create_audience_contact(
                    &state.list_id,
                    &CreateAudienceContactRequest {
                        email_channel: Some(CreateAudienceContactRequestEmailChannel {
                            email: Some(contact_email.to_string()),
                            marketing_consent: Some(CreateAudienceContactRequestEmailChannelMarketingConsent {
                                status: Some(CreateAudienceContactRequestEmailChannelMarketingConsentStatus::Confirmed),
                            }),
                        }),
                        ..Default::default()
                    },
                    None,
                )
                .await,
        )?;
        match contact.id {
            Some(id) if !id.is_empty() => {
                state.contact_id = Some(id);
                Ok(())
            }
            _ => Err("creating a contact returned no id".into()),
        }
    })
    .await?;

    let contact_id = state.contact_id.clone().unwrap_or_default();

    step("GET /3.0/audiences/{audience_id}/contacts/{contact_id} has source API - Generic", async {
        let contact = api(
            client
                .audiences
                .get_audience_contact(&state.list_id, &contact_id, &GetAudienceContactQueryRequest::default(), None)
                .await,
        )?;
        check(
            contact.id.as_deref() == Some(contact_id.as_str()),
            format!("id = {:?}, want {contact_id:?}", contact.id),
        )?;
        let source_name = contact.source.and_then(|source| source.name);
        check(
            source_name.as_deref() == Some("API - Generic"),
            format!("source.name = {source_name:?}, want \"API - Generic\""),
        )
    })
    .await?;

    step("PATCH /3.0/audiences/{audience_id}/contacts/{contact_id} sets FNAME", async {
        let contact = api(
            client
                .audiences
                .patch_audience_contact(
                    &state.list_id,
                    &contact_id,
                    &PatchAudienceContactRequest {
                        merge_fields: Some(HashMap::from([(
                            "FNAME".to_string(),
                            PatchAudienceContactRequestMergeFieldsValue::String("Freddie".into()),
                        )])),
                        ..Default::default()
                    },
                    None,
                )
                .await,
        )?;
        let fname = contact.merge_fields.as_ref().and_then(|fields| fields.get("FNAME"));
        check(
            matches!(fname, Some(AudiencesContactMergeFieldsValue::String(value)) if value == "Freddie"),
            format!("merge_fields.FNAME = {fname:?}, want \"Freddie\""),
        )
    })
    .await?;

    step("POST /3.0/audiences/{audience_id}/contacts/{contact_id}/actions/forget", async {
        api(
            client
                .audiences
                .post_audiences_contacts_actions_forget(&state.list_id, &contact_id, None)
                .await,
        )?;
        state.contact_forgotten = true;
        Ok(())
    })
    .await?;

    step("POST /3.0/lists/{list_id}/members/{subscriber_hash}/actions/delete-permanent", async {
        api(
            client
                .lists
                .create_member_action_delete_permanent(&state.list_id, &subscriber_hash(member_email), None)
                .await,
        )?;
        state.member_deleted = true;
        Ok(())
    })
    .await?;

    step("GET /3.0/batches", async {
        api(
            client
                .batches
                .list(
                    &BatchesListQueryRequest {
                        count: Some(1),
                        ..Default::default()
                    },
                    None,
                )
                .await,
        )?;
        Ok(())
    })
    .await?;

    step("GET /3.0/ecommerce/stores", async {
        api(
            client
                .ecommerce
                .list_stores(
                    &ListStoresQueryRequest {
                        count: Some(1),
                        ..Default::default()
                    },
                    None,
                )
                .await,
        )?;
        Ok(())
    })
    .await
}
