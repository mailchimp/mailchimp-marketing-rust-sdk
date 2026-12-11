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

/// The Connected Site associated with the store.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ECommerceStoreConnectedSite {
    /// The unique identifier for the connected site.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_foreign_id: Option<String>,
    /// The script used to connect your site with Mailchimp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_script: Option<ECommerceStoreConnectedSiteSiteScript>,
}

impl ECommerceStoreConnectedSite {
    pub fn builder() -> ECommerceStoreConnectedSiteBuilder {
        <ECommerceStoreConnectedSiteBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ECommerceStoreConnectedSiteBuilder {
    site_foreign_id: Option<String>,
    site_script: Option<ECommerceStoreConnectedSiteSiteScript>,
}

impl ECommerceStoreConnectedSiteBuilder {
    pub fn site_foreign_id(mut self, value: impl Into<String>) -> Self {
        self.site_foreign_id = Some(value.into());
        self
    }

    pub fn site_script(mut self, value: ECommerceStoreConnectedSiteSiteScript) -> Self {
        self.site_script = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ECommerceStoreConnectedSite`].
    pub fn build(self) -> Result<ECommerceStoreConnectedSite, BuildError> {
        Ok(ECommerceStoreConnectedSite {
            site_foreign_id: self.site_foreign_id,
            site_script: self.site_script,
        })
    }
}
