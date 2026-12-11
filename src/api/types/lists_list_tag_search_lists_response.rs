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

/// A list of tags matching the input query.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListTagSearchListsResponse {
    /// A list of matching tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<ListTagSearchListsResponseTagsItem>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListTagSearchListsResponse {
    pub fn builder() -> ListTagSearchListsResponseBuilder {
        <ListTagSearchListsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListTagSearchListsResponseBuilder {
    tags: Option<Vec<ListTagSearchListsResponseTagsItem>>,
    total_items: Option<i64>,
}

impl ListTagSearchListsResponseBuilder {
    pub fn tags(mut self, value: Vec<ListTagSearchListsResponseTagsItem>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListTagSearchListsResponse`].
    pub fn build(self) -> Result<ListTagSearchListsResponse, BuildError> {
        Ok(ListTagSearchListsResponse {
            tags: self.tags,
            total_items: self.total_items,
        })
    }
}
