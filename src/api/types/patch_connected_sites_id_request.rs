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
pub struct PatchConnectedSitesIdRequest {
    /// The unique identifier for the list associated with the connected site. Required before enabling the Mailchimp tracking pixel. Can only be set for connected sites that aren't linked to an e-commerce store.
    #[serde(default)]
    pub list_id: String,
}

impl PatchConnectedSitesIdRequest {
    pub fn builder() -> PatchConnectedSitesIdRequestBuilder {
        <PatchConnectedSitesIdRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PatchConnectedSitesIdRequestBuilder {
    list_id: Option<String>,
}

impl PatchConnectedSitesIdRequestBuilder {
    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PatchConnectedSitesIdRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`list_id`](PatchConnectedSitesIdRequestBuilder::list_id)
    pub fn build(self) -> Result<PatchConnectedSitesIdRequest, BuildError> {
        Ok(PatchConnectedSitesIdRequest {
            list_id: self
                .list_id
                .ok_or_else(|| BuildError::missing_field("list_id"))?,
        })
    }
}
