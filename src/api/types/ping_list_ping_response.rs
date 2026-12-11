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

/// API health status.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListPingResponse {
    /// This will return a constant string value if the request is successful. Ex. "Everything's Chimpy!"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_status: Option<String>,
}

impl ListPingResponse {
    pub fn builder() -> ListPingResponseBuilder {
        <ListPingResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListPingResponseBuilder {
    health_status: Option<String>,
}

impl ListPingResponseBuilder {
    pub fn health_status(mut self, value: impl Into<String>) -> Self {
        self.health_status = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListPingResponse`].
    pub fn build(self) -> Result<ListPingResponse, BuildError> {
        Ok(ListPingResponse {
            health_status: self.health_status,
        })
    }
}
