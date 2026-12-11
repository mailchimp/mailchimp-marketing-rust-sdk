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

/// A summary of the interaction with the campaign.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EmailActivityActivityItem {
    /// One of the following actions: 'open', 'click', or 'bounce'
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The IP address recorded for the action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    /// The date and time recorded for the action in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub timestamp: Option<DateTime<FixedOffset>>,
    /// If the action is a 'bounce', the type of bounce received: 'hard', 'soft'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// If the action is a 'click', the URL on which the member clicked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl EmailActivityActivityItem {
    pub fn builder() -> EmailActivityActivityItemBuilder {
        <EmailActivityActivityItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EmailActivityActivityItemBuilder {
    action: Option<String>,
    ip: Option<String>,
    timestamp: Option<DateTime<FixedOffset>>,
    r#type: Option<String>,
    url: Option<String>,
}

impl EmailActivityActivityItemBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn ip(mut self, value: impl Into<String>) -> Self {
        self.ip = Some(value.into());
        self
    }

    pub fn timestamp(mut self, value: DateTime<FixedOffset>) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EmailActivityActivityItem`].
    pub fn build(self) -> Result<EmailActivityActivityItem, BuildError> {
        Ok(EmailActivityActivityItem {
            action: self.action,
            ip: self.ip,
            timestamp: self.timestamp,
            r#type: self.r#type,
            url: self.url,
        })
    }
}
