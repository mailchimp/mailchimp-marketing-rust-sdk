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

/// abandonedBrowse automation details. abandonedBrowse is also known as Product Retargeting Email or Retarget Site Visitors on the web.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ECommerceStoreAutomationsAbandonedBrowse {
    /// Unique ID of automation parent campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Whether this store supports the abandonedBrowse automation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_supported: Option<bool>,
    /// Status of the abandonedBrowse automation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ECommerceStoreAutomationsAbandonedBrowseStatus>,
}

impl ECommerceStoreAutomationsAbandonedBrowse {
    pub fn builder() -> ECommerceStoreAutomationsAbandonedBrowseBuilder {
        <ECommerceStoreAutomationsAbandonedBrowseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ECommerceStoreAutomationsAbandonedBrowseBuilder {
    id: Option<String>,
    is_supported: Option<bool>,
    status: Option<ECommerceStoreAutomationsAbandonedBrowseStatus>,
}

impl ECommerceStoreAutomationsAbandonedBrowseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_supported(mut self, value: bool) -> Self {
        self.is_supported = Some(value);
        self
    }

    pub fn status(mut self, value: ECommerceStoreAutomationsAbandonedBrowseStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ECommerceStoreAutomationsAbandonedBrowse`].
    pub fn build(self) -> Result<ECommerceStoreAutomationsAbandonedBrowse, BuildError> {
        Ok(ECommerceStoreAutomationsAbandonedBrowse {
            id: self.id,
            is_supported: self.is_supported,
            status: self.status,
        })
    }
}
