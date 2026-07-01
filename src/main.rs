use std::marker::PhantomData;
use std::ptr::NonNull;

pub struct Boks<T> {
    p: NonNull<T>,
    _t: PhantomData<T>
}

impl<T> Drop for Boks<T> {
    fn drop(&mut self) {
        // SAFETY: p was constructed froma BoX in the first place, and has not been freed otherwise since self still exists (otherwise, drop coul not be called)
        unsafe { Box::from_raw(self.p.as_mut()) };
    }
}

impl<T> Boks<T> {
    pub fn ny(t: T) -> Self {
        Boks {
            //SAFETY: box never creates a null pointer.
            p: unsafe{NonNull::new_unchecked(Box::into_raw(Box::new(t)))},
            _t: PhantomData     
        }
    }
}

impl<T> std::ops::Deref for Boks<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        // SAFETY: is valid since it was constructed from a valid T,  and turned intoa pointer through box whixh creates aligned pointers,
        // and hasn't been freed, since self is alive
        unsafe { &*self.p.as_ref() }
    }
}

impl<T> std::ops::DerefMut for Boks<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: is valid since it was constructed from a valid T,  and turned intoa pointer through box whixh creates aligned pointers,
        // and hasn't been freed, since self is alive . also, since we have &mut slef, no other mutuable reference has been given out to p.
        unsafe { &mut *self.p.as_mut() }
    }
}

fn main() {
    let x = 42;
    let b = Boks::ny(x);
    println!("{:?}", *b);

    let mut y = 42;
    let b = Boks::ny(&mut y);
    // println!("{:?}", y);

    let s = String::from("hie");
    let mut boks1 = Boks::ny(&*s);
}
