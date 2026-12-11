// Copyright © 2026 Intuit Inc.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// SPDX-License-Identifier: Apache-2.0

pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentDefinitionContactsWhatsappMarketingItem {
    /// Selects a subset of the contacts that cannot receive marketing. `confirmed`, or no value, selects all of these contacts. `denied` selects only the contacts that unsubscribed. `unknown` selects only the contacts that never subscribed. On email, these are the contacts that can receive only transactional email. If `sendable` is true, the only permitted value is `confirmed`. Do not use `consent` with `reason`. If a request breaks one of these rules, the API returns a 400 error. On email, `denied` also selects the contacts that an account admin unsubscribed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consent: Option<SegmentDefinitionContactsWhatsappMarketingItemConsent>,
    /// Selects the contacts that Mailchimp removed because of delivery problems (cleaned contacts). Use it only on email, and only when `sendable` is false. Do not use it with `consent`. If a request breaks one of these rules, the API returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<SegmentDefinitionContactsWhatsappMarketingItemReason>,
    /// Shows if the contacts can receive marketing on this channel now. Use it with `consent` and `reason` to select subscription statuses.
    #[serde(default)]
    pub sendable: bool,
}

impl SegmentDefinitionContactsWhatsappMarketingItem {
    pub fn builder() -> SegmentDefinitionContactsWhatsappMarketingItemBuilder {
        <SegmentDefinitionContactsWhatsappMarketingItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionContactsWhatsappMarketingItemBuilder {
    consent: Option<SegmentDefinitionContactsWhatsappMarketingItemConsent>,
    reason: Option<SegmentDefinitionContactsWhatsappMarketingItemReason>,
    sendable: Option<bool>,
}

impl SegmentDefinitionContactsWhatsappMarketingItemBuilder {
    pub fn consent(mut self, value: SegmentDefinitionContactsWhatsappMarketingItemConsent) -> Self {
        self.consent = Some(value);
        self
    }

    pub fn reason(mut self, value: SegmentDefinitionContactsWhatsappMarketingItemReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn sendable(mut self, value: bool) -> Self {
        self.sendable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinitionContactsWhatsappMarketingItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sendable`](SegmentDefinitionContactsWhatsappMarketingItemBuilder::sendable)
    pub fn build(self) -> Result<SegmentDefinitionContactsWhatsappMarketingItem, BuildError> {
        Ok(SegmentDefinitionContactsWhatsappMarketingItem {
            consent: self.consent,
            reason: self.reason,
            sendable: self
                .sendable
                .ok_or_else(|| BuildError::missing_field("sendable"))?,
        })
    }
}
