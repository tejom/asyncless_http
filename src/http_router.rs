use std::collections::HashMap;

use crate::http_server::{self, HTTPRequest, HTTPResponse};

const MAX_ROUTES: usize = 1024;
const MAX_ROUTE_PATH: usize = 128;
#[derive(Debug, PartialEq)]
pub enum RouteType {
    Label,
    Variable,
}

#[derive(Debug)]
pub struct RouteNode {
    name: String,
    route_type: RouteType,
    children: Vec<usize>,
    pub handler: Option<fn (http_server::HTTPRequest, &mut HTTPResponse) -> Result<(), usize>>
}

pub struct Router {
    nodes: Vec<RouteNode>,
}

impl Router {
    pub fn new() -> Self {
        // let base = RouteNode {
        //     name: "_".to_owned(),
        //     route_type: RouteType::Label,
        //     children: vec![1],
        // };
        let root_node = RouteNode {
            name: "/".to_owned(),
            route_type: RouteType::Label,
            children: Vec::new(),
            handler: None,
        };
        let mut nodes = Vec::with_capacity(MAX_ROUTES);
        //nodes.insert(0, base);
        nodes.insert(0, root_node);

        Self { nodes: nodes }
    }

    /// find the index of the node
    fn find_in_children<'a>(&self, p: &'a str, node_idx: usize) -> Option<(usize, Option<&'a str>)> {
        //println!("checking {} {}", p, node_idx);
        for child_idx in &self.nodes[node_idx].children {
            let child_node = &self.nodes[*child_idx];
            if p == child_node.name {
                //println!("match name -- {} {}", p, child_idx);
                return Some((*child_idx, None));
            }
            if child_node.route_type == RouteType::Variable {
                //println!("match variable -- {} {}", p, child_idx);
                return Some((*child_idx, Some(p)))
            } 
        }
        None
    }

    pub fn add_route(&mut self, url_path: &str, handler: fn(HTTPRequest, &mut HTTPResponse) -> Result<(), usize>) {
        let new_idx = self.insert(url_path);
        self.nodes[new_idx].handler = Some(handler);
    }

    pub fn insert(&mut self, url_path: &str) -> usize {
        let mut cur_node_idx = 0;

        for p in url_path.split("/").collect::<Vec<&str>>() {
            //println!("iteration {} {} {:?} ", p, cur_node_idx, self.nodes);
            if let Some(next_idx) = self.find_in_children(p, cur_node_idx) {
                (cur_node_idx, _) = next_idx;
                continue;
            }

            //println!("no match -- {}", p);
            let ty = match (p.chars().nth(0), p.chars().last()) {
                (Some('<'), Some('>')) => RouteType::Variable,
                _ => RouteType::Label
            };
            
            let new_node = RouteNode {
                name: p.to_owned(),
                route_type: ty,
                children: Vec::new(),
                handler: None
            };
            let sz = self.nodes.len();
            self.nodes.push(new_node);
            self.nodes[cur_node_idx].children.push(sz);
            cur_node_idx = sz;
        }
        cur_node_idx
    }

    pub fn look_up<'a>(&self, url_path: &'a str) -> Option<(&RouteNode, Option<Vec<&'a str>>)> {
        let mut cur_node_idx = 0;
        // special case this for now
        if url_path == "/" {
            return Some((&self.nodes[0], None))
        }
        let mut params = vec![];
        for p in url_path.split("/").collect::<Vec<&str>>() {
            //println!("iteration {} {} {:?} ", p, cur_node_idx, self.nodes);
            if let Some((next_idx, segment)) = self.find_in_children(p, cur_node_idx) {
                cur_node_idx =  next_idx;
                if let Some(s) = segment {
                    params.push(s);
                }
                continue;
            }

            //println!("no match -- {}", p);
            return None;
        }
        Some((&self.nodes[cur_node_idx], Some(params)))
    }
}

#[cfg(test)]
mod tests {
    use crate::http_router::{RouteType, Router};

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
        let (p, _) = r.look_up("/test/foo").expect("should be found");

        assert_eq!("foo", p.name);

        assert!(r.look_up("/not/real").is_none())
    }

    #[test]
    fn variable_insert_and_lookup() {
        let mut r = Router::new();
        r.insert("/test/<foo>/");
        let (p, params) = r.look_up("/test/abc").expect("should be found");

        assert_eq!(RouteType::Variable, p.route_type);
        assert_eq!(params.expect("should be a vec of params")[0], "abc");

        assert!(r.look_up("/not/real").is_none())
    }

    #[test]
    fn variable_insert_and_lookup_longer_path() {
        let mut r = Router::new();
        r.insert("/test/<foo>/bar");
        let (p, params) = r.look_up("/test/abc/bar").expect("should be found");

        assert_eq!(RouteType::Label, p.route_type);
        assert_eq!(params.expect("should be a vec of params")[0], "abc");

        assert!(r.look_up("/not/real").is_none())
    }
    
    #[test]
    fn root_path() {
        let r = Router::new();
        let (p, params) = r.look_up("/").expect("should be found");

        assert_eq!(RouteType::Label, p.route_type);
        assert_eq!(params, Option::None);
    }
}
