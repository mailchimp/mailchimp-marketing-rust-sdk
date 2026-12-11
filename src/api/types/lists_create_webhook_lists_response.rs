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
pub struct CreateWebhookListsResponse {
    #[serde(flatten)]
    pub list_webhooks_fields: ListWebhooks,
    /// The HMAC signing secret. Returned exactly once at creation. This should be stored securely; if lost, delete and recreate the webhook to obtain a new secret.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signing_secret: Option<String>,
}

impl CreateWebhookListsResponse {
    pub fn builder() -> CreateWebhookListsResponseBuilder {
        <CreateWebhookListsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateWebhookListsResponseBuilder {
    list_webhooks_fields: Option<ListWebhooks>,
    signing_secret: Option<String>,
}

impl CreateWebhookListsResponseBuilder {
    pub fn list_webhooks_fields(mut self, value: ListWebhooks) -> Self {
        self.list_webhooks_fields = Some(value);
        self
    }

    pub fn signing_secret(mut self, value: impl Into<String>) -> Self {
        self.signing_secret = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateWebhookListsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`list_webhooks_fields`](CreateWebhookListsResponseBuilder::list_webhooks_fields)
    pub fn build(self) -> Result<CreateWebhookListsResponse, BuildError> {
        Ok(CreateWebhookListsResponse {
            list_webhooks_fields: self
                .list_webhooks_fields
                .ok_or_else(|| BuildError::missing_field("list_webhooks_fields"))?,
            signing_secret: self.signing_secret,
        })
    }
}
