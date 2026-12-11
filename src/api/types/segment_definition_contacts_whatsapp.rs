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

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentDefinitionContactsWhatsapp {
    /// The marketing subscription statuses that the segment includes on this channel. Each entry selects one or more statuses. The segment includes the contacts of all entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketing: Option<Vec<SegmentDefinitionContactsWhatsappMarketingItem>>,
    /// Reserved. Do not use this property. If a request includes it, the API returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactional: Option<Vec<SegmentDefinitionContactsWhatsappTransactionalItem>>,
}

impl SegmentDefinitionContactsWhatsapp {
    pub fn builder() -> SegmentDefinitionContactsWhatsappBuilder {
        <SegmentDefinitionContactsWhatsappBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionContactsWhatsappBuilder {
    marketing: Option<Vec<SegmentDefinitionContactsWhatsappMarketingItem>>,
    transactional: Option<Vec<SegmentDefinitionContactsWhatsappTransactionalItem>>,
}

impl SegmentDefinitionContactsWhatsappBuilder {
    pub fn marketing(mut self, value: Vec<SegmentDefinitionContactsWhatsappMarketingItem>) -> Self {
        self.marketing = Some(value);
        self
    }

    pub fn transactional(
        mut self,
        value: Vec<SegmentDefinitionContactsWhatsappTransactionalItem>,
    ) -> Self {
        self.transactional = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinitionContactsWhatsapp`].
    pub fn build(self) -> Result<SegmentDefinitionContactsWhatsapp, BuildError> {
        Ok(SegmentDefinitionContactsWhatsapp {
            marketing: self.marketing,
            transactional: self.transactional,
        })
    }
}
