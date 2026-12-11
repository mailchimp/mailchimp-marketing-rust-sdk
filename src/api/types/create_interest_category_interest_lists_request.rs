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
pub struct CreateInterestCategoryInterestListsRequest {
    /// The display order for interests.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_order: Option<i64>,
    /// The name of the interest. This can be shown publicly on a subscription form.
    #[serde(default)]
    pub name: String,
}

impl CreateInterestCategoryInterestListsRequest {
    pub fn builder() -> CreateInterestCategoryInterestListsRequestBuilder {
        <CreateInterestCategoryInterestListsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateInterestCategoryInterestListsRequestBuilder {
    display_order: Option<i64>,
    name: Option<String>,
}

impl CreateInterestCategoryInterestListsRequestBuilder {
    pub fn display_order(mut self, value: i64) -> Self {
        self.display_order = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateInterestCategoryInterestListsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](CreateInterestCategoryInterestListsRequestBuilder::name)
    pub fn build(self) -> Result<CreateInterestCategoryInterestListsRequest, BuildError> {
        Ok(CreateInterestCategoryInterestListsRequest {
            display_order: self.display_order,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
