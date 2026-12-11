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

/// The campaign's targeting with each segment's type. `regular` covers tags and saved segments; `advanced` covers advanced segments. Segment IDs alone cannot distinguish the two. Returned when you get or update a single campaign. Omitted from list and create responses, for campaigns that send to the whole audience, and for older campaigns saved before segment types were recorded. Read-only: `PATCH` takes `segments` and `excluded_segments`, keeps the type of IDs already on the campaign, and adds new IDs (and IDs on older campaigns) as `regular`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SmsCampaignCampaignSegments {
    /// The segments this campaign sends to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inclusions: Option<Vec<SmsCampaignCampaignSegmentsInclusionsItem>>,
    /// The segments excluded from this campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclusions: Option<Vec<SmsCampaignCampaignSegmentsExclusionsItem>>,
}

impl SmsCampaignCampaignSegments {
    pub fn builder() -> SmsCampaignCampaignSegmentsBuilder {
        <SmsCampaignCampaignSegmentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SmsCampaignCampaignSegmentsBuilder {
    inclusions: Option<Vec<SmsCampaignCampaignSegmentsInclusionsItem>>,
    exclusions: Option<Vec<SmsCampaignCampaignSegmentsExclusionsItem>>,
}

impl SmsCampaignCampaignSegmentsBuilder {
    pub fn inclusions(mut self, value: Vec<SmsCampaignCampaignSegmentsInclusionsItem>) -> Self {
        self.inclusions = Some(value);
        self
    }

    pub fn exclusions(mut self, value: Vec<SmsCampaignCampaignSegmentsExclusionsItem>) -> Self {
        self.exclusions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SmsCampaignCampaignSegments`].
    pub fn build(self) -> Result<SmsCampaignCampaignSegments, BuildError> {
        Ok(SmsCampaignCampaignSegments {
            inclusions: self.inclusions,
            exclusions: self.exclusions,
        })
    }
}
