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

/// The HTML and plain-text content for a campaign.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CampaignContent {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<CampaignContentLinksItem>>,
    /// The Archive HTML for the campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive_html: Option<String>,
    /// The raw HTML for the campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// The plain-text portion of the campaign. If left unspecified, we'll generate this automatically.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plain_text: Option<String>,
    /// Content options for multivariate campaigns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variate_contents: Option<Vec<CampaignContentVariateContentsItem>>,
}

impl CampaignContent {
    pub fn builder() -> CampaignContentBuilder {
        <CampaignContentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CampaignContentBuilder {
    links: Option<Vec<CampaignContentLinksItem>>,
    archive_html: Option<String>,
    html: Option<String>,
    plain_text: Option<String>,
    variate_contents: Option<Vec<CampaignContentVariateContentsItem>>,
}

impl CampaignContentBuilder {
    pub fn links(mut self, value: Vec<CampaignContentLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn archive_html(mut self, value: impl Into<String>) -> Self {
        self.archive_html = Some(value.into());
        self
    }

    pub fn html(mut self, value: impl Into<String>) -> Self {
        self.html = Some(value.into());
        self
    }

    pub fn plain_text(mut self, value: impl Into<String>) -> Self {
        self.plain_text = Some(value.into());
        self
    }

    pub fn variate_contents(mut self, value: Vec<CampaignContentVariateContentsItem>) -> Self {
        self.variate_contents = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CampaignContent`].
    pub fn build(self) -> Result<CampaignContent, BuildError> {
        Ok(CampaignContent {
            links: self.links,
            archive_html: self.archive_html,
            html: self.html,
            plain_text: self.plain_text,
            variate_contents: self.variate_contents,
        })
    }
}
