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

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListSearchCampaignsResponseResultsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign: Option<Campaigns>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

impl ListSearchCampaignsResponseResultsItem {
    pub fn builder() -> ListSearchCampaignsResponseResultsItemBuilder {
        <ListSearchCampaignsResponseResultsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSearchCampaignsResponseResultsItemBuilder {
    campaign: Option<Campaigns>,
    snippet: Option<String>,
}

impl ListSearchCampaignsResponseResultsItemBuilder {
    pub fn campaign(mut self, value: Campaigns) -> Self {
        self.campaign = Some(value);
        self
    }

    pub fn snippet(mut self, value: impl Into<String>) -> Self {
        self.snippet = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListSearchCampaignsResponseResultsItem`].
    pub fn build(self) -> Result<ListSearchCampaignsResponseResultsItem, BuildError> {
        Ok(ListSearchCampaignsResponseResultsItem {
            campaign: self.campaign,
            snippet: self.snippet,
        })
    }
}
