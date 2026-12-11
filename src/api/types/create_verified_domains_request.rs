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
pub struct CreateVerifiedDomainsRequest {
    /// The e-mail address at the domain you want to verify. This will receive a two-factor challenge to be used in the verify action.
    #[serde(default)]
    pub verification_email: String,
}

impl CreateVerifiedDomainsRequest {
    pub fn builder() -> CreateVerifiedDomainsRequestBuilder {
        <CreateVerifiedDomainsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateVerifiedDomainsRequestBuilder {
    verification_email: Option<String>,
}

impl CreateVerifiedDomainsRequestBuilder {
    pub fn verification_email(mut self, value: impl Into<String>) -> Self {
        self.verification_email = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateVerifiedDomainsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`verification_email`](CreateVerifiedDomainsRequestBuilder::verification_email)
    pub fn build(self) -> Result<CreateVerifiedDomainsRequest, BuildError> {
        Ok(CreateVerifiedDomainsRequest {
            verification_email: self
                .verification_email
                .ok_or_else(|| BuildError::missing_field("verification_email"))?,
        })
    }
}
