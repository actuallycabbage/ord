use super::*;

pub(crate) const MAX_READ_CLIENTS: u32 = 32;

pub(crate) struct Manager {
  settings: Settings,
}

pub(crate) fn new(settings: &Settings) -> Result<r2d2::Pool<Manager>, r2d2::Error> {
  // Most commands never need concurrent reads. Open clients on demand and
  // avoid a probe RPC per checkout: the transport reconnects stale sockets.
  r2d2::Pool::builder()
    .max_size(MAX_READ_CLIENTS)
    .min_idle(Some(0))
    .connection_timeout(Duration::from_secs(15))
    .test_on_check_out(false)
    .build(Manager {
      settings: settings.clone(),
    })
}

impl r2d2::ManageConnection for Manager {
  type Connection = Client;
  type Error = std::io::Error;

  fn connect(&self) -> Result<Client, Self::Error> {
    self
      .settings
      .bitcoin_rpc_client(None)
      .map_err(std::io::Error::other)
  }

  fn is_valid(&self, client: &mut Client) -> Result<(), Self::Error> {
    client.get_block_count().map_err(std::io::Error::other)?;
    Ok(())
  }

  fn has_broken(&self, _: &mut Client) -> bool {
    // A panic during an RPC can poison the transport's socket mutex.
    thread::panicking()
  }
}
