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

/// A specific feedback message from a specific campaign.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateFeedbackCampaignsResponse {
    /// The block id for the editable block that the feedback addresses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<i64>,
    /// The status of feedback.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_complete: Option<bool>,
    /// The content of the feedback.
    #[serde(default)]
    pub message: String,
}

impl CreateFeedbackCampaignsResponse {
    pub fn builder() -> CreateFeedbackCampaignsResponseBuilder {
        <CreateFeedbackCampaignsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateFeedbackCampaignsResponseBuilder {
    block_id: Option<i64>,
    is_complete: Option<bool>,
    message: Option<String>,
}

impl CreateFeedbackCampaignsResponseBuilder {
    pub fn block_id(mut self, value: i64) -> Self {
        self.block_id = Some(value);
        self
    }

    pub fn is_complete(mut self, value: bool) -> Self {
        self.is_complete = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateFeedbackCampaignsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](CreateFeedbackCampaignsResponseBuilder::message)
    pub fn build(self) -> Result<CreateFeedbackCampaignsResponse, BuildError> {
        Ok(CreateFeedbackCampaignsResponse {
            block_id: self.block_id,
            is_complete: self.is_complete,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
