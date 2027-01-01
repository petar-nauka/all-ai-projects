use windows_sys::Win32::System::SystemInformation::GetLocalTime;

/// A moment by the clock of this computer, as it is written into a table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Now {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
}

const MONTHS: [(&str, &str); 12] = [
    ("януари", "January"),
    ("февруари", "February"),
    ("март", "March"),
    ("април", "April"),
    ("май", "May"),
    ("юни", "June"),
    ("юли", "July"),
    ("август", "August"),
    ("септември", "September"),
    ("октомври", "October"),
    ("ноември", "November"),
    ("декември", "December"),
];

impl Now {
    pub fn here() -> Self {
        // SAFETY: the structure is only numbers, and the call fills all of it.
        let t = unsafe {
            let mut t = std::mem::zeroed();
            GetLocalTime(&mut t);
            t
        };
        Self { year: t.wYear, month: t.wMonth, day: t.wDay, hour: t.wHour, minute: t.wMinute }
    }

    /// „27 декември 2026, 18:05“, “27 December 2026, 18:05”. Only for a reader: the program never
    /// reads it again.
    pub(crate) fn words(&self) -> String {
        let (bulgarian, english) = MONTHS[usize::from(self.month).clamp(1, 12) - 1];
        let month = desk_words::text(bulgarian, english);
        format!("{} {month} {}, {:02}:{:02}", self.day, self.year, self.hour, self.minute)
    }

    /// `2026-12-27-1805`, the name of a table. It holds no word of the question.
    pub(crate) fn name(&self) -> String {
        let Self { year, month, day, hour, minute } = self;
        format!("{year}-{month:02}-{day:02}-{hour:02}{minute:02}")
    }
}
