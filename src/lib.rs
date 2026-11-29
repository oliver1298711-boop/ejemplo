pub struct Pija {
    longitud: i32,
    grosor: i32,
    color: String,
}

impl Pija {
    fn new(longitud: i32, grosor: i32, color: &str) -> Pija {
        Pija {
            longitud, 
            grosor, 
            color.to_string(),
        }
    }
}