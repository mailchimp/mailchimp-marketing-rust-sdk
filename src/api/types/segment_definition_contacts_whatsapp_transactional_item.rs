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
pub struct SegmentDefinitionContactsWhatsappTransactionalItem {
    /// If true, the segment includes the contacts that can receive only transactional email. The API accepts false, but false selects no contacts.
    #[serde(default)]
    pub sendable: bool,
}

impl SegmentDefinitionContactsWhatsappTransactionalItem {
    pub fn builder() -> SegmentDefinitionContactsWhatsappTransactionalItemBuilder {
        <SegmentDefinitionContactsWhatsappTransactionalItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionContactsWhatsappTransactionalItemBuilder {
    sendable: Option<bool>,
}

impl SegmentDefinitionContactsWhatsappTransactionalItemBuilder {
    pub fn sendable(mut self, value: bool) -> Self {
        self.sendable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinitionContactsWhatsappTransactionalItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sendable`](SegmentDefinitionContactsWhatsappTransactionalItemBuilder::sendable)
    pub fn build(self) -> Result<SegmentDefinitionContactsWhatsappTransactionalItem, BuildError> {
        Ok(SegmentDefinitionContactsWhatsappTransactionalItem {
            sendable: self
                .sendable
                .ok_or_else(|| BuildError::missing_field("sendable"))?,
        })
    }
}
