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
pub struct OpenActivityOpensItem {
    /// Indicates if the open was from an email client that use proxies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_proxy_open: Option<bool>,
    /// The date and time recorded for the action in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub timestamp: Option<DateTime<FixedOffset>>,
}

impl OpenActivityOpensItem {
    pub fn builder() -> OpenActivityOpensItemBuilder {
        <OpenActivityOpensItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OpenActivityOpensItemBuilder {
    is_proxy_open: Option<bool>,
    timestamp: Option<DateTime<FixedOffset>>,
}

impl OpenActivityOpensItemBuilder {
    pub fn is_proxy_open(mut self, value: bool) -> Self {
        self.is_proxy_open = Some(value);
        self
    }

    pub fn timestamp(mut self, value: DateTime<FixedOffset>) -> Self {
        self.timestamp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OpenActivityOpensItem`].
    pub fn build(self) -> Result<OpenActivityOpensItem, BuildError> {
        Ok(OpenActivityOpensItem {
            is_proxy_open: self.is_proxy_open,
            timestamp: self.timestamp,
        })
    }
}
