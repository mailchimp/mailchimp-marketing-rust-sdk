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

/// A specific event for a contact.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListMemberEventsListsResponseEventsItem {
    /// The name for this type of event ('purchased', 'visited', etc). Must be 2-30 characters in length
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The date and time the event occurred in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub occurred_at: Option<DateTime<FixedOffset>>,
    /// An optional list of properties
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<HashMap<String, String>>,
}

impl ListMemberEventsListsResponseEventsItem {
    pub fn builder() -> ListMemberEventsListsResponseEventsItemBuilder {
        <ListMemberEventsListsResponseEventsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMemberEventsListsResponseEventsItemBuilder {
    name: Option<String>,
    occurred_at: Option<DateTime<FixedOffset>>,
    properties: Option<HashMap<String, String>>,
}

impl ListMemberEventsListsResponseEventsItemBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn occurred_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.occurred_at = Some(value);
        self
    }

    pub fn properties(mut self, value: HashMap<String, String>) -> Self {
        self.properties = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListMemberEventsListsResponseEventsItem`].
    pub fn build(self) -> Result<ListMemberEventsListsResponseEventsItem, BuildError> {
        Ok(ListMemberEventsListsResponseEventsItem {
            name: self.name,
            occurred_at: self.occurred_at,
            properties: self.properties,
        })
    }
}
