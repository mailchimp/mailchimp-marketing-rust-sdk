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

/// The preview for the campaign, rendered by social networks like Facebook and Twitter. [Learn more](https://mailchimp.com/help/enable-and-customize-social-cards/).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateCampaignsRequestSocialCard {
    /// A short summary of the campaign to display.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The url for the header image for the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// The title for the card. Typically the subject line of the campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl CreateCampaignsRequestSocialCard {
    pub fn builder() -> CreateCampaignsRequestSocialCardBuilder {
        <CreateCampaignsRequestSocialCardBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCampaignsRequestSocialCardBuilder {
    description: Option<String>,
    image_url: Option<String>,
    title: Option<String>,
}

impl CreateCampaignsRequestSocialCardBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn image_url(mut self, value: impl Into<String>) -> Self {
        self.image_url = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateCampaignsRequestSocialCard`].
    pub fn build(self) -> Result<CreateCampaignsRequestSocialCard, BuildError> {
        Ok(CreateCampaignsRequestSocialCard {
            description: self.description,
            image_url: self.image_url,
            title: self.title,
        })
    }
}
