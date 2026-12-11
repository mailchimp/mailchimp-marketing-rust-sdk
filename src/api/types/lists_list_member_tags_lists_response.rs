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

/// A list of tags assigned to a list member.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListMemberTagsListsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListMemberTagsListsResponseLinksItem>>,
    /// A list of tags assigned to the list member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<ListMemberTagsListsResponseTagsItem>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListMemberTagsListsResponse {
    pub fn builder() -> ListMemberTagsListsResponseBuilder {
        <ListMemberTagsListsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMemberTagsListsResponseBuilder {
    links: Option<Vec<ListMemberTagsListsResponseLinksItem>>,
    tags: Option<Vec<ListMemberTagsListsResponseTagsItem>>,
    total_items: Option<i64>,
}

impl ListMemberTagsListsResponseBuilder {
    pub fn links(mut self, value: Vec<ListMemberTagsListsResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<ListMemberTagsListsResponseTagsItem>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListMemberTagsListsResponse`].
    pub fn build(self) -> Result<ListMemberTagsListsResponse, BuildError> {
        Ok(ListMemberTagsListsResponse {
            links: self.links,
            tags: self.tags,
            total_items: self.total_items,
        })
    }
}
