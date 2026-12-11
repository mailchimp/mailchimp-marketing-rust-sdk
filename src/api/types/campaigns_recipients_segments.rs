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

/// The segments the campaign is sent to or excludes.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CampaignsRecipientsSegments {
    /// Segments whose contacts are excluded from the campaign's recipients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded: Option<Vec<CampaignsRecipientsSegmentsExcludedItem>>,
    /// Segments the campaign is sent to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<CampaignsRecipientsSegmentsTargetsItem>>,
}

impl CampaignsRecipientsSegments {
    pub fn builder() -> CampaignsRecipientsSegmentsBuilder {
        <CampaignsRecipientsSegmentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CampaignsRecipientsSegmentsBuilder {
    excluded: Option<Vec<CampaignsRecipientsSegmentsExcludedItem>>,
    targets: Option<Vec<CampaignsRecipientsSegmentsTargetsItem>>,
}

impl CampaignsRecipientsSegmentsBuilder {
    pub fn excluded(mut self, value: Vec<CampaignsRecipientsSegmentsExcludedItem>) -> Self {
        self.excluded = Some(value);
        self
    }

    pub fn targets(mut self, value: Vec<CampaignsRecipientsSegmentsTargetsItem>) -> Self {
        self.targets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CampaignsRecipientsSegments`].
    pub fn build(self) -> Result<CampaignsRecipientsSegments, BuildError> {
        Ok(CampaignsRecipientsSegments {
            excluded: self.excluded,
            targets: self.targets,
        })
    }
}
