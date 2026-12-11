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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateInterestCategoryListsRequest {
    /// The order that the categories are displayed in the list. Lower numbers display first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_order: Option<i64>,
    /// The text description of this category. This field appears on signup forms and is often phrased as a question.
    #[serde(default)]
    pub title: String,
    /// Determines how this category’s interests appear on signup forms.
    pub r#type: CreateInterestCategoryListsRequestType,
}

impl CreateInterestCategoryListsRequest {
    pub fn builder() -> CreateInterestCategoryListsRequestBuilder {
        <CreateInterestCategoryListsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateInterestCategoryListsRequestBuilder {
    display_order: Option<i64>,
    title: Option<String>,
    r#type: Option<CreateInterestCategoryListsRequestType>,
}

impl CreateInterestCategoryListsRequestBuilder {
    pub fn display_order(mut self, value: i64) -> Self {
        self.display_order = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: CreateInterestCategoryListsRequestType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateInterestCategoryListsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`title`](CreateInterestCategoryListsRequestBuilder::title)
    /// - [`r#type`](CreateInterestCategoryListsRequestBuilder::r#type)
    pub fn build(self) -> Result<CreateInterestCategoryListsRequest, BuildError> {
        Ok(CreateInterestCategoryListsRequest {
            display_order: self.display_order,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
