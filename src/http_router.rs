use std::collections::HashMap;

const MAX_ROUTES: usize = 1024;
const MAX_ROUTE_PATH: usize = 128;
#[derive(Debug)]
enum RouteType {
    Label,
    Variable,
}

#[derive(Debug)]
struct RouteNode {
    name: String,
    route_type: RouteType,
    children: Vec<usize>,
}

pub struct Router {
    nodes: Vec<RouteNode>,
}

impl Router {
    pub fn new()->Self{
        let base = RouteNode{
            name: "_".to_owned(),
            route_type: RouteType::Label,
            children: vec![1],
        };
        let root_node = RouteNode{
            name: "/".to_owned(),
            route_type: RouteType::Label,
            children: Vec::new(),
        };
        let mut nodes = Vec::with_capacity(MAX_ROUTES);
        nodes.insert(0, base);
        nodes.insert(1, root_node);
        
        Self { nodes: nodes }
    }

    fn find_in_children(&self, p: &str, node_idx: usize) -> Option<usize> {
        println!("checking {} {}", p , node_idx);
        for child_idx in &self.nodes[node_idx].children {
            if p == self.nodes[*child_idx].name {
                println!("match -- {} {}", p, child_idx);
                return Some(*child_idx)
            }
        }
        None
    }

    pub fn insert(&mut self, url_path: &str){
    
        let mut cur_node_idx = 0;

        for p in url_path.split_inclusive("/").collect::<Vec<&str>>(){
            println!("iteration {} {} {:?} ", p, cur_node_idx, self.nodes);
            if let Some(next_idx) = self.find_in_children(p, cur_node_idx) {
                cur_node_idx = next_idx;
                continue;
            }

            println!("no match -- {}", p);
            let new_node = RouteNode{
                name: p.to_owned(),
                route_type: RouteType::Label,
                children: Vec::new(),
            };
            let sz = self.nodes.len();
            self.nodes.push(new_node);
            self.nodes[cur_node_idx].children.push(sz);
            cur_node_idx = sz;
        };

    }

    pub fn look_up(&self, url_path: &str) -> Option<&RouteNode>{
        let mut cur_node_idx = 0;

        for p in url_path.split_inclusive("/").collect::<Vec<&str>>(){
            println!("iteration {} {} {:?} ", p, cur_node_idx, self.nodes);
            if let Some(next_idx) = self.find_in_children(p, cur_node_idx) {
                cur_node_idx = next_idx;
                continue;
            }

            println!("no match -- {}", p);
            return None
        };
        Some(&self.nodes[cur_node_idx])
    }
}


#[cfg(test)]
    mod tests {
        use crate::http_router::Router;

        #[test]
        fn basic_insert() {
            let mut r = Router::new();
            r.insert("/test/foo");
            r.insert("/test/bar");
            // 3 (test, foo, bar) + 2 root
            assert_eq!(5, r.nodes.len());
            assert_eq!("bar", r.nodes[4].name);
            assert_eq!(2, r.nodes[2].children.len())
        }

        #[test]
        fn basic_insert_and_lookup() {
            let mut r = Router::new();
            r.insert("/test/foo");
            let p = r.look_up("/test/foo").expect("should be found");

            assert_eq!("foo", p.name);

            assert!(r.look_up("/not/real").is_none())
        }
    }
