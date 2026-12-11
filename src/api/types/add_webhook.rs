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

/// Configure a webhook for the given list.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AddWebhook {
    /// The events that can trigger the webhook and whether they are enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<AddWebhookEvents>,
    /// The possible sources of any events that can trigger the webhook and whether they are enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<AddWebhookSources>,
    /// A valid URL for the Webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl AddWebhook {
    pub fn builder() -> AddWebhookBuilder {
        <AddWebhookBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddWebhookBuilder {
    events: Option<AddWebhookEvents>,
    sources: Option<AddWebhookSources>,
    url: Option<String>,
}

impl AddWebhookBuilder {
    pub fn events(mut self, value: AddWebhookEvents) -> Self {
        self.events = Some(value);
        self
    }

    pub fn sources(mut self, value: AddWebhookSources) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AddWebhook`].
    pub fn build(self) -> Result<AddWebhook, BuildError> {
        Ok(AddWebhook {
            events: self.events,
            sources: self.sources,
            url: self.url,
        })
    }
}
