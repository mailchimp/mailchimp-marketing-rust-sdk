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
pub struct CreateActionVerifyVerifiedDomainsRequest {
    /// The code that was sent to the email address provided when adding a new domain to verify.
    #[serde(default)]
    pub code: String,
}

impl CreateActionVerifyVerifiedDomainsRequest {
    pub fn builder() -> CreateActionVerifyVerifiedDomainsRequestBuilder {
        <CreateActionVerifyVerifiedDomainsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateActionVerifyVerifiedDomainsRequestBuilder {
    code: Option<String>,
}

impl CreateActionVerifyVerifiedDomainsRequestBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateActionVerifyVerifiedDomainsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](CreateActionVerifyVerifiedDomainsRequestBuilder::code)
    pub fn build(self) -> Result<CreateActionVerifyVerifiedDomainsRequest, BuildError> {
        Ok(CreateActionVerifyVerifiedDomainsRequest {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
        })
    }
}
