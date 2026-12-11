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
pub struct CreateAudienceContactRequestSmsChannel {
    /// A contact's current consent status for SMS marketing communications. See the [Audiences (BETA) documentation](https://mailchimp.com/developer/marketing/docs/audiences-introduction) to learn about supported values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketing_consent: Option<CreateAudienceContactRequestSmsChannelMarketingConsent>,
    /// SMS Phone Number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sms_phone: Option<String>,
}

impl CreateAudienceContactRequestSmsChannel {
    pub fn builder() -> CreateAudienceContactRequestSmsChannelBuilder {
        <CreateAudienceContactRequestSmsChannelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAudienceContactRequestSmsChannelBuilder {
    marketing_consent: Option<CreateAudienceContactRequestSmsChannelMarketingConsent>,
    sms_phone: Option<String>,
}

impl CreateAudienceContactRequestSmsChannelBuilder {
    pub fn marketing_consent(
        mut self,
        value: CreateAudienceContactRequestSmsChannelMarketingConsent,
    ) -> Self {
        self.marketing_consent = Some(value);
        self
    }

    pub fn sms_phone(mut self, value: impl Into<String>) -> Self {
        self.sms_phone = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateAudienceContactRequestSmsChannel`].
    pub fn build(self) -> Result<CreateAudienceContactRequestSmsChannel, BuildError> {
        Ok(CreateAudienceContactRequestSmsChannel {
            marketing_consent: self.marketing_consent,
            sms_phone: self.sms_phone,
        })
    }
}
