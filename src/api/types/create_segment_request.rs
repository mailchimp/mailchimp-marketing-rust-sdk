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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateSegmentRequest {
    pub definition: SegmentDefinition,
    /// The unique ID of the list that contains the segment.
    #[serde(default)]
    pub list_id: String,
    /// The name of the segment.
    #[serde(default)]
    pub name: String,
}

impl CreateSegmentRequest {
    pub fn builder() -> CreateSegmentRequestBuilder {
        <CreateSegmentRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSegmentRequestBuilder {
    definition: Option<SegmentDefinition>,
    list_id: Option<String>,
    name: Option<String>,
}

impl CreateSegmentRequestBuilder {
    pub fn definition(mut self, value: SegmentDefinition) -> Self {
        self.definition = Some(value);
        self
    }

    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateSegmentRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`definition`](CreateSegmentRequestBuilder::definition)
    /// - [`list_id`](CreateSegmentRequestBuilder::list_id)
    /// - [`name`](CreateSegmentRequestBuilder::name)
    pub fn build(self) -> Result<CreateSegmentRequest, BuildError> {
        Ok(CreateSegmentRequest {
            definition: self
                .definition
                .ok_or_else(|| BuildError::missing_field("definition"))?,
            list_id: self
                .list_id
                .ok_or_else(|| BuildError::missing_field("list_id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
