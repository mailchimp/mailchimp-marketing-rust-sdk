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

/// A list of available segments.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListSegmentsListsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListSegmentsListsResponseLinksItem>>,
    /// The list id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_id: Option<String>,
    /// An array of objects, each representing a list segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<Vec<List>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListSegmentsListsResponse {
    pub fn builder() -> ListSegmentsListsResponseBuilder {
        <ListSegmentsListsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSegmentsListsResponseBuilder {
    links: Option<Vec<ListSegmentsListsResponseLinksItem>>,
    list_id: Option<String>,
    segments: Option<Vec<List>>,
    total_items: Option<i64>,
}

impl ListSegmentsListsResponseBuilder {
    pub fn links(mut self, value: Vec<ListSegmentsListsResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn segments(mut self, value: Vec<List>) -> Self {
        self.segments = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListSegmentsListsResponse`].
    pub fn build(self) -> Result<ListSegmentsListsResponse, BuildError> {
        Ok(ListSegmentsListsResponse {
            links: self.links,
            list_id: self.list_id,
            segments: self.segments,
            total_items: self.total_items,
        })
    }
}
