use futures::stream::StreamExt;
use netlink_sys::{AsyncSocket, SocketAddr};
use netlink_packet_route::{RouteNetlinkMessage::NewRoute,route::RouteAttribute};
use netlink_packet_core::NetlinkPayload::InnerMessage;
use rtnetlink::{
    constants::{RTMGRP_IPV4_ROUTE, RTMGRP_IPV6_ROUTE},
    new_connection,
};

#[tokio::main]
async fn main() -> Result<(), String> {
    let (mut connection, _, mut messages) =
        new_connection().map_err(|e| format!("{e}"))?;

    let mgroup_flags = RTMGRP_IPV4_ROUTE | RTMGRP_IPV6_ROUTE;

    let addr = SocketAddr::new(0, mgroup_flags);
    connection
        .socket_mut()
        .socket_mut()
        .bind(&addr)
        .expect("failed to bind");
    tokio::spawn(connection);

    while let Some((message, _)) = messages.next().await {
        let payload = message.payload;
        
        match payload {
            InnerMessage(NewRoute(route_message)) => {
                let header = &route_message.header;
                let attributes: &Vec<RouteAttribute> = &route_message.attributes;
                let ip = attributes.iter().find_map(|x| {
                    if let RouteAttribute::PrefSource(source) = x {
                        Some(source)
                    }
                    else {
                        None
                    }
                });

                match (header.destination_prefix_length, ip) {
                    (0, Some(address)) => {
                        println!("New default route found with IP: {:?}", address)
                    }
                    _ => {}
                }
            }
            _ => {},
        }
    }
    Ok(())
}