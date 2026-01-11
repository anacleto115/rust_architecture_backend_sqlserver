use std::collections::HashMap;

pub struct RLinqList<T>
{
    pub list_generic: Vec<T>,
    pub iterable: Vec<T>,
}

impl<T: Clone + 'static + PartialEq + Default> RLinqList<T>
{
    pub fn new(iterable: Vec<T>) -> Self 
    {
        return RLinqList::<T> { 
            list_generic: Vec::new(),
            iterable: iterable
        };
    }
    
    pub fn _to_list(&mut self) -> Vec<T> 
    { 
        let mut _temp: Vec<T> = Vec::new();
        let iter = Clone::clone(&self.iterable).into_iter();
        
        iter.for_each(|x| { 
            _temp.push(x.clone());
        });
        return _temp;
    }
    
    pub fn _to_dictionary(&mut self, expresion: &dyn Fn(T) -> String) -> HashMap<String, T>
    { 
        let mut _temp: HashMap<String, T> = HashMap::new();
        let iter = Clone::clone(&self.iterable).into_iter();

        iter.for_each(|x| { 
            _temp.insert(expresion(x.clone()), x.clone());
        });
        return _temp;
    }

    pub fn _where(&mut self, expresion: &dyn Fn(T) -> bool) -> &mut RLinqList::<T>
    { 
        self.list_generic = Vec::new();
        let iter = Clone::clone(&self.iterable).into_iter();
        
        iter.for_each(|x| { 
            if !expresion(x.clone())
            {
                return;
            }
            self.list_generic.push(x);
        });
        self.iterable = self.list_generic.clone();
        return self;
    }

    pub fn _select(&mut self, expresion: &dyn Fn(T) -> bool) -> Vec<bool>
    { 
        let mut _temp: Vec<bool> = Vec::new();
        let iter = Clone::clone(&self.iterable).into_iter();
        
        iter.for_each(|x| { 
            if !expresion(x.clone())
            {
                return;
            }
            _temp.push(expresion(x.clone()));
        });
        return _temp;
    }

    pub fn _select_any<R: Clone>(&mut self, expresion: &dyn Fn(T) -> R) -> Vec<R>
    { 
        let mut _temp: Vec<R> = Vec::new();
        let iter = Clone::clone(&self.iterable).into_iter();
        
        iter.for_each(|x| { 
            _temp.push(expresion(x.clone()));
        });
        return _temp;
    }

    pub fn _order_by<R: Clone + Ord>(&mut self, expresion: &dyn Fn(T) -> R) -> Vec<T>
    { 
        let mut _temp: Vec<T> = Vec::new();
        let iter = Clone::clone(&self.iterable).into_iter();
        
        iter.for_each(|x| { 
            _temp.push(x.clone());
        });
        _temp.sort_by(|_t, _t2| expresion(_t.clone()).cmp(&expresion(_t2.clone())));
        return _temp;
    }

    pub fn _order_by_descending<R: Clone + Ord>(&mut self, expresion: &dyn Fn(T) -> R) -> Vec<T>
    { 
        let mut _temp: Vec<T> = Vec::new();
        let iter = Clone::clone(&self.iterable).into_iter();
        
        iter.for_each(|x| { 
            _temp.push(x.clone());
        });
        _temp.sort_by(|_t, _t2| expresion(_t2.clone()).cmp(&expresion(_t.clone())));
        return _temp;
    }

    // Join -------------------------------------------------------------------
    pub fn _join(&mut self, list2: Vec<T>, expresion: &dyn Fn(T, T) -> bool) -> &mut RLinqList::<T>
    { 
        self.list_generic = Vec::new();

        for x1 in &self.iterable
        { 
            for x2 in &list2
            {
                if !expresion(x1.clone(), x2.clone())
                {
                    continue;
                }
                self.list_generic.push(x1.clone());
            }
        }
        self.iterable = self.list_generic.clone();
        return self;
    }

    // GroupBy, ToLookup ------------------------------------------------------
    pub fn _group_by(&mut self, expresion: &dyn Fn(T) -> String) -> HashMap<String, Vec<T>>
    { 
        let mut _temp: HashMap<String, Vec<T>> = HashMap::new();
        let iter = Clone::clone(&self.iterable).into_iter();

        iter.for_each(|x| { 
            if !_temp.contains_key(&expresion(x.clone())) 
            {
                _temp.insert(expresion(x.clone()), Vec::new());
            }
            let mut _list: Vec<T> = _temp[&expresion(x.clone())].clone();
            _list.push(x.clone());
            _temp.insert(expresion(x.clone()), _list);
        });
        return _temp;
    }

    pub fn _to_look_up(&mut self, expresion: &dyn Fn(T) -> String) -> HashMap<String, i32>
    { 
        let mut _temp: HashMap<String, i32> = HashMap::new();
        let iter = Clone::clone(&self.iterable).into_iter();

        iter.for_each(|x| { 
            if !_temp.contains_key(&expresion(x.clone())) 
            {
                _temp.insert(expresion(x.clone()), 1);
                return;
            }
            _temp.insert(expresion(x.clone()), _temp[&expresion(x.clone())] + 1);
        });
        return _temp;
    }

    // Any, All, Contains -----------------------------------------------------
    pub fn _any(&mut self, expresion: &dyn Fn(T) -> bool) -> bool
    { 
        let iter = Clone::clone(&self.iterable).into_iter();
        let mut _response = false;

        iter.for_each(|x| { 
            if expresion(x.clone())
            {
                _response = true;
                return;
            }
        });
        return _response;
    }

    pub fn _all(&mut self, expresion: &dyn Fn(T) -> bool) -> bool
    { 
        let iter = Clone::clone(&self.iterable).into_iter();
        let mut _response = true;

        iter.for_each(|x| { 
            if !expresion(x.clone())
            {
                _response = false;
                return;
            }
        });
        return _response;
    }

    pub fn _constain(&mut self, element: T) -> bool
    { 
        let iter = Clone::clone(&self.iterable).into_iter();
        let mut _response = false;

        iter.for_each(|x| { 
            if element == x.clone()
            {
                _response = true;
                return;
            }
        });
        return _response;
    }

    // Count, Sum, Min, Max, Average, Aggregate ---------------------------------
    pub fn _count(&mut self, expresion: &dyn Fn(T) -> bool) -> i32
    { 
        let mut _temp: Vec<T> = Vec::new();
        let iter = Clone::clone(&self.iterable).into_iter();
        
        iter.for_each(|x| { 
            if !expresion(x.clone())
            {
                return;
            }
            _temp.push(x.clone());
        });
        return _temp.len().try_into().unwrap();
    }

    pub fn _sum(&mut self, expresion: &dyn Fn(T) -> i32) -> i32
    { 
        let iter = Clone::clone(&self.iterable).into_iter();
        let mut _response: i32 = 0;

        iter.for_each(|x| { 
            _response = _response + expresion(x.clone());
        });
        return _response;
    }

    pub fn _min(&mut self, expresion: &dyn Fn(T) -> i32) -> i32
    { 
        let iter = Clone::clone(&self.iterable).into_iter();
        let mut _response: i32 = expresion(self.iterable[0].clone());

        iter.for_each(|x| { 
            if expresion(x.clone()) < _response
            {
                _response = expresion(x.clone());
            }
        });
        return _response;
    }

    pub fn _max(&mut self, expresion: &dyn Fn(T) -> i32) -> i32
    { 
        let iter = Clone::clone(&self.iterable).into_iter();
        let mut _response: i32 = expresion(self.iterable[0].clone());

        iter.for_each(|x| { 
            if expresion(x.clone()) > _response
            {
                _response = expresion(x.clone());
            }
        });
        return _response;
    }

    pub fn _average(&mut self, expresion: &dyn Fn(T) -> i32) -> f32
    { 
        let iter = Clone::clone(&self.iterable).into_iter();
        let mut _response: f32 = 0.0;
        let mut _temp: i32 = 0;

        iter.for_each(|x| { 
            _temp = _temp + expresion(x.clone());
        });
        _response = _temp as f32 / self.iterable.len() as f32;
        return _response;
    }

    // Take, Skip, TakeWhile, SkipWhile ---------------------------------------
    pub fn _take(&mut self, size:  i32) -> &mut RLinqList::<T>
    { 
        self.list_generic = Vec::new();
        
        let mut count: i32 = 0;
        for x in &self.iterable
        {
            count = count + 1;
            self.list_generic.push(x.clone());
            if count >= size
            {
                break;
            }
        }
        self.iterable = self.list_generic.clone();
        return self;
    }

    pub fn _skip(&mut self, size:  i32) -> &mut RLinqList::<T>
    { 
        self.list_generic = Vec::new();
        
        let mut count: i32 = 0;
        for x in &self.iterable
        {
            count = count + 1;
            if count <= size
            {
                continue;
            }
            self.list_generic.push(x.clone());
        }
        self.iterable = self.list_generic.clone();
        return self;
    }

    pub fn _take_while(&mut self, expresion: &dyn Fn(T) -> bool) -> &mut RLinqList::<T>
    { 
        return self._where(expresion);
    }

    pub fn _skip_while(&mut self, expresion: &dyn Fn(T) -> bool) -> &mut RLinqList::<T>
    { 
        self.list_generic = Vec::new();
        let iter = Clone::clone(&self.iterable).into_iter();
        
        iter.for_each(|x| { 
            if !expresion(x.clone())
            {
                self.list_generic.push(x);
            }
        });
        self.iterable = self.list_generic.clone();
        return self;
    }

    // Distinct, Union, Intersect, Except -------------------------------------
    pub fn _union(&mut self, list2: Vec<T>) -> &mut RLinqList::<T>
    { 
        self.list_generic = Vec::new();
        self.list_generic = [self.iterable.clone(), list2.clone()].concat();
        self.iterable = self.list_generic.clone();
        return self;
    }

    pub fn _distinct(&mut self) -> &mut RLinqList::<T>
    { 
        self.list_generic = Vec::new();
        let iter = Clone::clone(&self.iterable).into_iter();

        let mut _temp : Vec<T> = Vec::new();
        iter.for_each(|x1| { 
            if !_temp.contains(&x1) 
            { 
                _temp.push(x1.clone());
                return;
            }
        });
        self.list_generic.extend(_temp);
        self.iterable = self.list_generic.clone();
        self.list_generic.dedup();
        return self;
    }

    pub fn _intersect(&mut self, list2: Vec<T>, expresion: &dyn Fn(T, T) -> bool) -> &mut RLinqList::<T>
    { 
        self.list_generic = Vec::new();

        for x1 in &self.iterable
        { 
            for x2 in &list2
            {
                if !expresion(x1.clone(), x2.clone())
                {
                    continue;
                }
                self.list_generic.push(x2.clone());
            }
        }
        self.iterable = self.list_generic.clone();
        return self;
    }

    pub fn _except(&mut self, list2: Vec<T>) -> &mut RLinqList::<T>
    { 
        self.list_generic = Vec::new();
        let mut _temp : Vec<T> = self.iterable.clone();

        for x1 in &list2
        {
            if !self.iterable.contains(&x1) 
            { 
                _temp.push(x1.clone());
            }
        }
        self.list_generic.extend(_temp);
        self.iterable = self.list_generic.clone();
        return self;
    }

    // First, FirstOrDefault, Last, LastOrDefault, ElementAt, ElementAtOrDefault
    // Single, SingleOrDefault -------------------------------------------------
    pub fn _first(&mut self) -> T
    { 
        return self.iterable.clone().first().cloned().unwrap();
    }

    pub fn _first_or_default(&mut self, expresion: &dyn Fn(T) -> bool) -> T
    { 
        self.list_generic = Vec::new();

        let mut _response: T = T::default();
        for x in &self.iterable
        {
            if expresion(x.clone())
            {
                _response = x.clone();
                break;
            }
        }
        return _response;
    }

    pub fn _last(&mut self) -> T
    { 
        return self.iterable.clone().last().cloned().unwrap();
    }

    pub fn _last_or_default(&mut self, expresion: &dyn Fn(T) -> bool) -> T
    { 
        self.list_generic = Vec::new();
        let _temp = &mut self.iterable.clone();
        _temp.reverse();

        let mut _response: T = T::default();
        for x in _temp
        {
            if expresion(x.clone())
            {
                _response = x.clone();
                break;
            }
        }
        return _response;
    }

    pub fn _element_at(&mut self, position: usize) -> T
    { 
        return self.iterable.clone().get(position).cloned().unwrap();
    }

    pub fn _element_at_or_default(&mut self, position: usize) -> T
    { 
        return self._element_at(position);
    }

    // AsEnumerable, ToDictionary, Cast<TResult> ---------------
    pub fn _cast<R: Clone>(&mut self, expresion: &dyn Fn(T) -> R) -> Vec<R>
    { 
        let mut _temp: Vec<R> = Vec::new();
        let iter = Clone::clone(&self.iterable).into_iter();
        
        iter.for_each(|x| { 
            _temp.push(expresion(x.clone()));
        });
        return _temp;
    }
}