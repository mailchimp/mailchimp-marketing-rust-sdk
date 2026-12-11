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
pub struct CreateBatchesRequest {
    /// An array of objects that describes operations to perform.
    #[serde(default)]
    pub operations: Vec<CreateBatchesRequestOperationsItem>,
}

impl CreateBatchesRequest {
    pub fn builder() -> CreateBatchesRequestBuilder {
        <CreateBatchesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateBatchesRequestBuilder {
    operations: Option<Vec<CreateBatchesRequestOperationsItem>>,
}

impl CreateBatchesRequestBuilder {
    pub fn operations(mut self, value: Vec<CreateBatchesRequestOperationsItem>) -> Self {
        self.operations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateBatchesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`operations`](CreateBatchesRequestBuilder::operations)
    pub fn build(self) -> Result<CreateBatchesRequest, BuildError> {
        Ok(CreateBatchesRequest {
            operations: self
                .operations
                .ok_or_else(|| BuildError::missing_field("operations"))?,
        })
    }
}
