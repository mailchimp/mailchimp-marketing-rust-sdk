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
pub struct ListMemberTagsListsResponseTagsItem {
    /// The date and time the tag was added to the list member in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub date_added: Option<DateTime<FixedOffset>>,
    /// The unique id for the tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// The name of the tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl ListMemberTagsListsResponseTagsItem {
    pub fn builder() -> ListMemberTagsListsResponseTagsItemBuilder {
        <ListMemberTagsListsResponseTagsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMemberTagsListsResponseTagsItemBuilder {
    date_added: Option<DateTime<FixedOffset>>,
    id: Option<i64>,
    name: Option<String>,
}

impl ListMemberTagsListsResponseTagsItemBuilder {
    pub fn date_added(mut self, value: DateTime<FixedOffset>) -> Self {
        self.date_added = Some(value);
        self
    }

    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListMemberTagsListsResponseTagsItem`].
    pub fn build(self) -> Result<ListMemberTagsListsResponseTagsItem, BuildError> {
        Ok(ListMemberTagsListsResponseTagsItem {
            date_added: self.date_added,
            id: self.id,
            name: self.name,
        })
    }
}
