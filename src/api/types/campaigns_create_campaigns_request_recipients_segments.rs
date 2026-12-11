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

/// The target and excluded segments for the new campaign. If `segment_opts` is sent too, as when another campaign's GET recipients are copied, it must describe the target these segments give the campaign, or the request returns an error. Up to 10 segments in each list.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateCampaignsRequestRecipientsSegments {
    /// Segments whose contacts are excluded. At most 10.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded: Option<Vec<serde_json::Value>>,
    /// Segments to send to. At most 10.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<serde_json::Value>>,
}

impl CreateCampaignsRequestRecipientsSegments {
    pub fn builder() -> CreateCampaignsRequestRecipientsSegmentsBuilder {
        <CreateCampaignsRequestRecipientsSegmentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCampaignsRequestRecipientsSegmentsBuilder {
    excluded: Option<Vec<serde_json::Value>>,
    targets: Option<Vec<serde_json::Value>>,
}

impl CreateCampaignsRequestRecipientsSegmentsBuilder {
    pub fn excluded(mut self, value: Vec<serde_json::Value>) -> Self {
        self.excluded = Some(value);
        self
    }

    pub fn targets(mut self, value: Vec<serde_json::Value>) -> Self {
        self.targets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCampaignsRequestRecipientsSegments`].
    pub fn build(self) -> Result<CreateCampaignsRequestRecipientsSegments, BuildError> {
        Ok(CreateCampaignsRequestRecipientsSegments {
            excluded: self.excluded,
            targets: self.targets,
        })
    }
}
