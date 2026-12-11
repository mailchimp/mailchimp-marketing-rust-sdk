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

/// A list of this category's interests
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListInterestCategoryInterestsListsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListInterestCategoryInterestsListsResponseLinksItem>>,
    /// The id for the interest category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<String>,
    /// An array of this category's interests
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interests: Option<Vec<Interest>>,
    /// The unique list id that the interests belong to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_id: Option<String>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListInterestCategoryInterestsListsResponse {
    pub fn builder() -> ListInterestCategoryInterestsListsResponseBuilder {
        <ListInterestCategoryInterestsListsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListInterestCategoryInterestsListsResponseBuilder {
    links: Option<Vec<ListInterestCategoryInterestsListsResponseLinksItem>>,
    category_id: Option<String>,
    interests: Option<Vec<Interest>>,
    list_id: Option<String>,
    total_items: Option<i64>,
}

impl ListInterestCategoryInterestsListsResponseBuilder {
    pub fn links(
        mut self,
        value: Vec<ListInterestCategoryInterestsListsResponseLinksItem>,
    ) -> Self {
        self.links = Some(value);
        self
    }

    pub fn category_id(mut self, value: impl Into<String>) -> Self {
        self.category_id = Some(value.into());
        self
    }

    pub fn interests(mut self, value: Vec<Interest>) -> Self {
        self.interests = Some(value);
        self
    }

    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListInterestCategoryInterestsListsResponse`].
    pub fn build(self) -> Result<ListInterestCategoryInterestsListsResponse, BuildError> {
        Ok(ListInterestCategoryInterestsListsResponse {
            links: self.links,
            category_id: self.category_id,
            interests: self.interests,
            list_id: self.list_id,
            total_items: self.total_items,
        })
    }
}
