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

/// Subscriber location information.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateMemberListsRequestLocation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<UpdateMemberListsRequestLocationLatitude>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<UpdateMemberListsRequestLocationLongitude>,
}

impl UpdateMemberListsRequestLocation {
    pub fn builder() -> UpdateMemberListsRequestLocationBuilder {
        <UpdateMemberListsRequestLocationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateMemberListsRequestLocationBuilder {
    latitude: Option<UpdateMemberListsRequestLocationLatitude>,
    longitude: Option<UpdateMemberListsRequestLocationLongitude>,
}

impl UpdateMemberListsRequestLocationBuilder {
    pub fn latitude(mut self, value: UpdateMemberListsRequestLocationLatitude) -> Self {
        self.latitude = Some(value);
        self
    }

    pub fn longitude(mut self, value: UpdateMemberListsRequestLocationLongitude) -> Self {
        self.longitude = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateMemberListsRequestLocation`].
    pub fn build(self) -> Result<UpdateMemberListsRequestLocation, BuildError> {
        Ok(UpdateMemberListsRequestLocation {
            latitude: self.latitude,
            longitude: self.longitude,
        })
    }
}
