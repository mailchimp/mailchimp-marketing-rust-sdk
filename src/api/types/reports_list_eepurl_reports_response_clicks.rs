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

/// A summary of the click-throughs on the campaign's URL.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListEepurlReportsResponseClicks {
    /// The total number of clicks to the campaign's URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clicks: Option<i64>,
    /// The timestamp for the first click to the URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub first_click: Option<DateTime<FixedOffset>>,
    /// The timestamp for the last click to the URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub last_click: Option<DateTime<FixedOffset>>,
    /// A summary of the top click locations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locations: Option<Vec<ListEepurlReportsResponseClicksLocationsItem>>,
}

impl ListEepurlReportsResponseClicks {
    pub fn builder() -> ListEepurlReportsResponseClicksBuilder {
        <ListEepurlReportsResponseClicksBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListEepurlReportsResponseClicksBuilder {
    clicks: Option<i64>,
    first_click: Option<DateTime<FixedOffset>>,
    last_click: Option<DateTime<FixedOffset>>,
    locations: Option<Vec<ListEepurlReportsResponseClicksLocationsItem>>,
}

impl ListEepurlReportsResponseClicksBuilder {
    pub fn clicks(mut self, value: i64) -> Self {
        self.clicks = Some(value);
        self
    }

    pub fn first_click(mut self, value: DateTime<FixedOffset>) -> Self {
        self.first_click = Some(value);
        self
    }

    pub fn last_click(mut self, value: DateTime<FixedOffset>) -> Self {
        self.last_click = Some(value);
        self
    }

    pub fn locations(mut self, value: Vec<ListEepurlReportsResponseClicksLocationsItem>) -> Self {
        self.locations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListEepurlReportsResponseClicks`].
    pub fn build(self) -> Result<ListEepurlReportsResponseClicks, BuildError> {
        Ok(ListEepurlReportsResponseClicks {
            clicks: self.clicks,
            first_click: self.first_click,
            last_click: self.last_click,
            locations: self.locations,
        })
    }
}
