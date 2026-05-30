pub struct MoveKeys {

    pub w_press: bool,
    pub a_press: bool,
    pub s_press: bool,
    pub d_press: bool,
    pub space_press: bool,
    pub lshift_press: bool,
}

impl MoveKeys {

    pub fn new() -> MoveKeys {
        Self{
            w_press: false,
            a_press: false,
            s_press: false,
            d_press: false,
            space_press: false,
            lshift_press: false,
            
        }
    }
}
