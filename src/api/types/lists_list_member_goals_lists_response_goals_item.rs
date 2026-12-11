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

/// A single instance of a goal activity.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListMemberGoalsListsResponseGoalsItem {
    /// Any extra data passed with the Goal event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// The name/type of Goal event triggered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// The id for a Goal event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal_id: Option<i64>,
    /// The date and time the user last triggered the Goal event in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub last_visited_at: Option<DateTime<FixedOffset>>,
}

impl ListMemberGoalsListsResponseGoalsItem {
    pub fn builder() -> ListMemberGoalsListsResponseGoalsItemBuilder {
        <ListMemberGoalsListsResponseGoalsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMemberGoalsListsResponseGoalsItemBuilder {
    data: Option<String>,
    event: Option<String>,
    goal_id: Option<i64>,
    last_visited_at: Option<DateTime<FixedOffset>>,
}

impl ListMemberGoalsListsResponseGoalsItemBuilder {
    pub fn data(mut self, value: impl Into<String>) -> Self {
        self.data = Some(value.into());
        self
    }

    pub fn event(mut self, value: impl Into<String>) -> Self {
        self.event = Some(value.into());
        self
    }

    pub fn goal_id(mut self, value: i64) -> Self {
        self.goal_id = Some(value);
        self
    }

    pub fn last_visited_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.last_visited_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListMemberGoalsListsResponseGoalsItem`].
    pub fn build(self) -> Result<ListMemberGoalsListsResponseGoalsItem, BuildError> {
        Ok(ListMemberGoalsListsResponseGoalsItem {
            data: self.data,
            event: self.event,
            goal_id: self.goal_id,
            last_visited_at: self.last_visited_at,
        })
    }
}
