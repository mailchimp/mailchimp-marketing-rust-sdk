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

/// The script used to connect your site with Mailchimp.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ECommerceStoreConnectedSiteSiteScript {
    /// A pre-built script that you can copy-and-paste into your site to integrate it with Mailchimp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fragment: Option<String>,
    /// The URL used for any integrations that offer built-in support for connected sites.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl ECommerceStoreConnectedSiteSiteScript {
    pub fn builder() -> ECommerceStoreConnectedSiteSiteScriptBuilder {
        <ECommerceStoreConnectedSiteSiteScriptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ECommerceStoreConnectedSiteSiteScriptBuilder {
    fragment: Option<String>,
    url: Option<String>,
}

impl ECommerceStoreConnectedSiteSiteScriptBuilder {
    pub fn fragment(mut self, value: impl Into<String>) -> Self {
        self.fragment = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ECommerceStoreConnectedSiteSiteScript`].
    pub fn build(self) -> Result<ECommerceStoreConnectedSiteSiteScript, BuildError> {
        Ok(ECommerceStoreConnectedSiteSiteScript {
            fragment: self.fragment,
            url: self.url,
        })
    }
}
