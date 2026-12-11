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

/// A webhook configured for batch status updates.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BatchWebhook {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<Vec<BatchWebhookLinksItemItem>>>,
    /// Whether the webhook receives requests or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// A string that uniquely identifies this Batch Webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Whether outbound deliveries are HMAC-signed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signing_enabled: Option<bool>,
    /// A valid URL for the Webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl BatchWebhook {
    pub fn builder() -> BatchWebhookBuilder {
        <BatchWebhookBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BatchWebhookBuilder {
    links: Option<Vec<Vec<BatchWebhookLinksItemItem>>>,
    enabled: Option<bool>,
    id: Option<String>,
    signing_enabled: Option<bool>,
    url: Option<String>,
}

impl BatchWebhookBuilder {
    pub fn links(mut self, value: Vec<Vec<BatchWebhookLinksItemItem>>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn signing_enabled(mut self, value: bool) -> Self {
        self.signing_enabled = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BatchWebhook`].
    pub fn build(self) -> Result<BatchWebhook, BuildError> {
        Ok(BatchWebhook {
            links: self.links,
            enabled: self.enabled,
            id: self.id,
            signing_enabled: self.signing_enabled,
            url: self.url,
        })
    }
}
