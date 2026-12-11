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
pub struct CreateActionCreateResendCampaignsRequest {
    /// Which campaign resend shortcut to use. Default is `to_non_openers`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shortcut_type: Option<CreateActionCreateResendCampaignsRequestShortcutType>,
}

impl CreateActionCreateResendCampaignsRequest {
    pub fn builder() -> CreateActionCreateResendCampaignsRequestBuilder {
        <CreateActionCreateResendCampaignsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateActionCreateResendCampaignsRequestBuilder {
    shortcut_type: Option<CreateActionCreateResendCampaignsRequestShortcutType>,
}

impl CreateActionCreateResendCampaignsRequestBuilder {
    pub fn shortcut_type(
        mut self,
        value: CreateActionCreateResendCampaignsRequestShortcutType,
    ) -> Self {
        self.shortcut_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateActionCreateResendCampaignsRequest`].
    pub fn build(self) -> Result<CreateActionCreateResendCampaignsRequest, BuildError> {
        Ok(CreateActionCreateResendCampaignsRequest {
            shortcut_type: self.shortcut_type,
        })
    }
}
