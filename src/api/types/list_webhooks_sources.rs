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

/// The possible sources of any events that can trigger the webhook and whether they are enabled.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListWebhooksSources {
    /// Whether the webhook is triggered by admin-initiated actions in the web interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin: Option<bool>,
    /// Whether the webhook is triggered by actions initiated via the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api: Option<bool>,
    /// Whether the webhook is triggered by subscriber-initiated actions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<bool>,
}

impl ListWebhooksSources {
    pub fn builder() -> ListWebhooksSourcesBuilder {
        <ListWebhooksSourcesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListWebhooksSourcesBuilder {
    admin: Option<bool>,
    api: Option<bool>,
    user: Option<bool>,
}

impl ListWebhooksSourcesBuilder {
    pub fn admin(mut self, value: bool) -> Self {
        self.admin = Some(value);
        self
    }

    pub fn api(mut self, value: bool) -> Self {
        self.api = Some(value);
        self
    }

    pub fn user(mut self, value: bool) -> Self {
        self.user = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListWebhooksSources`].
    pub fn build(self) -> Result<ListWebhooksSources, BuildError> {
        Ok(ListWebhooksSources {
            admin: self.admin,
            api: self.api,
            user: self.user,
        })
    }
}
