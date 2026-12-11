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
pub struct CreateRemovedSubscriberAutomationsRequest {
    /// The list member's email address.
    #[serde(default)]
    pub email_address: String,
}

impl CreateRemovedSubscriberAutomationsRequest {
    pub fn builder() -> CreateRemovedSubscriberAutomationsRequestBuilder {
        <CreateRemovedSubscriberAutomationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateRemovedSubscriberAutomationsRequestBuilder {
    email_address: Option<String>,
}

impl CreateRemovedSubscriberAutomationsRequestBuilder {
    pub fn email_address(mut self, value: impl Into<String>) -> Self {
        self.email_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateRemovedSubscriberAutomationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email_address`](CreateRemovedSubscriberAutomationsRequestBuilder::email_address)
    pub fn build(self) -> Result<CreateRemovedSubscriberAutomationsRequest, BuildError> {
        Ok(CreateRemovedSubscriberAutomationsRequest {
            email_address: self
                .email_address
                .ok_or_else(|| BuildError::missing_field("email_address"))?,
        })
    }
}
