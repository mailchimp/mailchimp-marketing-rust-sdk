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

/// Additional content properties.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SmsCampaignContentProperties {
    /// The content type of the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// The sender identifier for the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender: Option<String>,
    /// The language of the opt-out message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optout_message_language: Option<String>,
}

impl SmsCampaignContentProperties {
    pub fn builder() -> SmsCampaignContentPropertiesBuilder {
        <SmsCampaignContentPropertiesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SmsCampaignContentPropertiesBuilder {
    content_type: Option<String>,
    sender: Option<String>,
    optout_message_language: Option<String>,
}

impl SmsCampaignContentPropertiesBuilder {
    pub fn content_type(mut self, value: impl Into<String>) -> Self {
        self.content_type = Some(value.into());
        self
    }

    pub fn sender(mut self, value: impl Into<String>) -> Self {
        self.sender = Some(value.into());
        self
    }

    pub fn optout_message_language(mut self, value: impl Into<String>) -> Self {
        self.optout_message_language = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SmsCampaignContentProperties`].
    pub fn build(self) -> Result<SmsCampaignContentProperties, BuildError> {
        Ok(SmsCampaignContentProperties {
            content_type: self.content_type,
            sender: self.sender,
            optout_message_language: self.optout_message_language,
        })
    }
}
