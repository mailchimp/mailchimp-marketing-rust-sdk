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

/// A summary of Twitter activity for a campaign.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListEepurlReportsResponseTwitter {
    /// The day and time of the first recorded tweet with a link to the campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_tweet: Option<String>,
    /// The day and time of the last recorded tweet with a link to the campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_tweet: Option<String>,
    /// The number of retweets that include a link to the campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retweets: Option<i64>,
    /// A summary of tweets that include a link to the campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statuses: Option<Vec<ListEepurlReportsResponseTwitterStatusesItem>>,
    /// The number of tweets including a link to the campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tweets: Option<i64>,
}

impl ListEepurlReportsResponseTwitter {
    pub fn builder() -> ListEepurlReportsResponseTwitterBuilder {
        <ListEepurlReportsResponseTwitterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListEepurlReportsResponseTwitterBuilder {
    first_tweet: Option<String>,
    last_tweet: Option<String>,
    retweets: Option<i64>,
    statuses: Option<Vec<ListEepurlReportsResponseTwitterStatusesItem>>,
    tweets: Option<i64>,
}

impl ListEepurlReportsResponseTwitterBuilder {
    pub fn first_tweet(mut self, value: impl Into<String>) -> Self {
        self.first_tweet = Some(value.into());
        self
    }

    pub fn last_tweet(mut self, value: impl Into<String>) -> Self {
        self.last_tweet = Some(value.into());
        self
    }

    pub fn retweets(mut self, value: i64) -> Self {
        self.retweets = Some(value);
        self
    }

    pub fn statuses(mut self, value: Vec<ListEepurlReportsResponseTwitterStatusesItem>) -> Self {
        self.statuses = Some(value);
        self
    }

    pub fn tweets(mut self, value: i64) -> Self {
        self.tweets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListEepurlReportsResponseTwitter`].
    pub fn build(self) -> Result<ListEepurlReportsResponseTwitter, BuildError> {
        Ok(ListEepurlReportsResponseTwitter {
            first_tweet: self.first_tweet,
            last_tweet: self.last_tweet,
            retweets: self.retweets,
            statuses: self.statuses,
            tweets: self.tweets,
        })
    }
}
