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

/// An individual click location.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListEepurlReportsResponseClicksLocationsItem {
    /// The two-digit country code for a recorded click.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// If available, a specific region where the click was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}

impl ListEepurlReportsResponseClicksLocationsItem {
    pub fn builder() -> ListEepurlReportsResponseClicksLocationsItemBuilder {
        <ListEepurlReportsResponseClicksLocationsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListEepurlReportsResponseClicksLocationsItemBuilder {
    country: Option<String>,
    region: Option<String>,
}

impl ListEepurlReportsResponseClicksLocationsItemBuilder {
    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn region(mut self, value: impl Into<String>) -> Self {
        self.region = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListEepurlReportsResponseClicksLocationsItem`].
    pub fn build(self) -> Result<ListEepurlReportsResponseClicksLocationsItem, BuildError> {
        Ok(ListEepurlReportsResponseClicksLocationsItem {
            country: self.country,
            region: self.region,
        })
    }
}
