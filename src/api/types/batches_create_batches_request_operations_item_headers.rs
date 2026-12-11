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

/// Any HTTP headers to include with the request.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateBatchesRequestOperationsItemHeaders {}

impl CreateBatchesRequestOperationsItemHeaders {
    pub fn builder() -> CreateBatchesRequestOperationsItemHeadersBuilder {
        <CreateBatchesRequestOperationsItemHeadersBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateBatchesRequestOperationsItemHeadersBuilder {}

impl CreateBatchesRequestOperationsItemHeadersBuilder {
    /// Consumes the builder and constructs a [`CreateBatchesRequestOperationsItemHeaders`].
    pub fn build(self) -> Result<CreateBatchesRequestOperationsItemHeaders, BuildError> {
        Ok(CreateBatchesRequestOperationsItemHeaders {})
    }
}
