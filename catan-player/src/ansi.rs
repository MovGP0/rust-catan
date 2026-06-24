pub mod clear {
    use std::fmt::{self, Display, Formatter};

    pub struct All;
    pub struct AfterCursor;

    impl Display for All {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "\x1B[2J")
        }
    }

    impl Display for AfterCursor {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "\x1B[0J")
        }
    }
}

pub mod color {
    use std::fmt::{self, Display, Formatter};

    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct AnsiValue(u8);

    impl AnsiValue {
        pub fn rgb(red: u8, green: u8, blue: u8) -> Self {
            Self(16 + 36 * red + 6 * green + blue)
        }
    }

    pub struct Reset;

    pub struct Fg<T>(pub T);
    pub struct Bg<T>(pub T);

    impl Display for Fg<AnsiValue> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "\x1B[38;5;{}m", self.0 .0)
        }
    }

    impl Display for Bg<AnsiValue> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "\x1B[48;5;{}m", self.0 .0)
        }
    }

    impl Display for Fg<Reset> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "\x1B[39m")
        }
    }

    impl Display for Bg<Reset> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "\x1B[49m")
        }
    }
}

pub mod cursor {
    use std::fmt::{self, Display, Formatter};

    pub struct Goto(pub u16, pub u16);
    pub struct Left(pub u16);
    pub struct Right(pub u16);
    pub struct Down(pub u16);

    impl Display for Goto {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "\x1B[{};{}H", self.1, self.0)
        }
    }

    impl Display for Left {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "\x1B[{}D", self.0)
        }
    }

    impl Display for Right {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "\x1B[{}C", self.0)
        }
    }

    impl Display for Down {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "\x1B[{}B", self.0)
        }
    }
}

pub mod style {
    use std::fmt::{self, Display, Formatter};

    pub struct Bold;
    pub struct Reset;

    impl Display for Bold {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "\x1B[1m")
        }
    }

    impl Display for Reset {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "\x1B[0m")
        }
    }
}
