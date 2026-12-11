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

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateSegmentListsRequest {
    /// The name of the segment.
    #[serde(default)]
    pub name: String,
    /// The [conditions of the segment](https://mailchimp.com/help/save-and-manage-segments/). Static and fuzzy segments don't have conditions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<CreateSegmentListsRequestOptions>,
    /// An array of emails to be used for a static segment. Any emails provided that are not present on the list will be ignored. Passing an empty array will create a static segment without any subscribers. This field cannot be provided with the options field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_segment: Option<Vec<String>>,
}

impl CreateSegmentListsRequest {
    pub fn builder() -> CreateSegmentListsRequestBuilder {
        <CreateSegmentListsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSegmentListsRequestBuilder {
    name: Option<String>,
    options: Option<CreateSegmentListsRequestOptions>,
    static_segment: Option<Vec<String>>,
}

impl CreateSegmentListsRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn options(mut self, value: CreateSegmentListsRequestOptions) -> Self {
        self.options = Some(value);
        self
    }

    pub fn static_segment(mut self, value: Vec<String>) -> Self {
        self.static_segment = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateSegmentListsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](CreateSegmentListsRequestBuilder::name)
    pub fn build(self) -> Result<CreateSegmentListsRequest, BuildError> {
        Ok(CreateSegmentListsRequest {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            options: self.options,
            static_segment: self.static_segment,
        })
    }
}
