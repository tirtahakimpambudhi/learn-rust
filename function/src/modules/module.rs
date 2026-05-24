

pub fn root_func() {
    println!("calling modules::root_func()");
}

pub mod sub_modules {
    pub fn root_func() {
        println!("calling modules::sub_modules::root_func()");
    }

    pub mod sub_sub_modules {
        pub fn root_func() {
            println!("calling modules::sub_sub_modules::root_func()");
        }

        pub fn call_all_func() {
            self::root_func();
            super::root_func();
            crate::modules::modules::root_func();
        }
    }
}