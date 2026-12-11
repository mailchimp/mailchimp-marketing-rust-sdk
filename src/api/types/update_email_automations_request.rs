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
pub struct UpdateEmailAutomationsRequest {
    /// The delay settings for an automation email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay: Option<UpdateEmailAutomationsRequestDelay>,
    /// Settings for the campaign including the email subject, from name, and from email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<UpdateEmailAutomationsRequestSettings>,
}

impl UpdateEmailAutomationsRequest {
    pub fn builder() -> UpdateEmailAutomationsRequestBuilder {
        <UpdateEmailAutomationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateEmailAutomationsRequestBuilder {
    delay: Option<UpdateEmailAutomationsRequestDelay>,
    settings: Option<UpdateEmailAutomationsRequestSettings>,
}

impl UpdateEmailAutomationsRequestBuilder {
    pub fn delay(mut self, value: UpdateEmailAutomationsRequestDelay) -> Self {
        self.delay = Some(value);
        self
    }

    pub fn settings(mut self, value: UpdateEmailAutomationsRequestSettings) -> Self {
        self.settings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateEmailAutomationsRequest`].
    pub fn build(self) -> Result<UpdateEmailAutomationsRequest, BuildError> {
        Ok(UpdateEmailAutomationsRequest {
            delay: self.delay,
            settings: self.settings,
        })
    }
}
