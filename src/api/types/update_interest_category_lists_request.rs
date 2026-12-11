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
pub struct UpdateInterestCategoryListsRequest {
    /// The order that the categories are displayed in the list. Lower numbers display first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_order: Option<i64>,
    /// The text description of this category. This field appears on signup forms and is often phrased as a question.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Determines how this category’s interests appear on signup forms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<UpdateInterestCategoryListsRequestType>,
}

impl UpdateInterestCategoryListsRequest {
    pub fn builder() -> UpdateInterestCategoryListsRequestBuilder {
        <UpdateInterestCategoryListsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateInterestCategoryListsRequestBuilder {
    display_order: Option<i64>,
    title: Option<String>,
    r#type: Option<UpdateInterestCategoryListsRequestType>,
}

impl UpdateInterestCategoryListsRequestBuilder {
    pub fn display_order(mut self, value: i64) -> Self {
        self.display_order = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: UpdateInterestCategoryListsRequestType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateInterestCategoryListsRequest`].
    pub fn build(self) -> Result<UpdateInterestCategoryListsRequest, BuildError> {
        Ok(UpdateInterestCategoryListsRequest {
            display_order: self.display_order,
            title: self.title,
            r#type: self.r#type,
        })
    }
}
