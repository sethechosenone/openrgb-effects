use flagset::FlagSet;

use crate::{DeserFromBuf, ReceivedMessage, SerToBuf};

impl<T> DeserFromBuf for FlagSet<T>
where
    T: flagset::Flags<Type = u32>,
{
    fn deserialize(buf: &mut ReceivedMessage<'_>) -> crate::OpenRgbResult<Self> {
        let value = buf.read_value::<u32>()?;
        // Patched: ignore flag bits this crate version doesn't know about,
        // so newer OpenRGB servers don't cause a ProtocolError.
        let flags = FlagSet::<T>::new_truncated(value);
        if flags.bits() != value {
            tracing::debug!(
                "Ignoring unknown flag bits {:#034b} (for {})",
                value & !flags.bits(),
                std::any::type_name::<T>()
            );
        }
        Ok(flags)
    }
}

impl<T> SerToBuf for FlagSet<T>
where
    T: flagset::Flags<Type = u32>,
{
    fn serialize(&self, buf: &mut crate::WriteMessage) -> crate::OpenRgbResult<()> {
        buf.write_u32(self.bits());
        Ok(())
    }
}
