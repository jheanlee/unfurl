/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Jhe-An Lee
 *
 */

use crate::error::Error;
use bytes::Bytes;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use tokio::sync::{mpsc, oneshot};
use tokio::task::LocalSet;
use tokio_util::sync::CancellationToken;
use tokio_util::task::JoinMap;

pub type DisplayFuture<'a> = Pin<Box<dyn Future<Output = Result<(), Error>> + 'a>>;

pub struct DisplayParts {
    pub rx: mpsc::Receiver<Bytes>,
}

pub trait DisplayRunner: 'static {
    fn new(
        id: u32,
        cancellation_token: CancellationToken,
        display_mode: DisplayMode,
    ) -> Result<(Box<dyn DisplayHandle>, Box<dyn DisplayRunner>, DisplayParts), Error>
    where
        Self: Sized;

    fn run(&mut self) -> DisplayFuture<'_>;
}

pub trait DisplayHandle: 'static {
    fn id(&self) -> u32;
    fn cancel(&self);
    fn resize(&self, mode: DisplayMode) -> DisplayFuture<'_>;
}

pub enum DisplayBackend {
    Evdi,
}

pub struct DisplayMode {
    pub height: u32,
    pub width: u32,
    pub refresh_rate: u32,
}

enum DispatchCommand {
    Create {
        mode: DisplayMode,
        reply: oneshot::Sender<Result<(u32, mpsc::Receiver<Bytes>), Error>>,
    },
    Update {
        id: u32,
        mode: DisplayMode,
        reply: oneshot::Sender<Result<(), Error>>,
    },
    Delete {
        id: u32,
        reply: oneshot::Sender<Result<(), Error>>,
    },
}

#[derive(Clone)]
pub struct DisplayDispatchHandle {
    command_tx: mpsc::UnboundedSender<DispatchCommand>,
}

impl DisplayDispatchHandle {
    pub async fn create(&self, mode: DisplayMode) -> Result<(u32, mpsc::Receiver<Bytes>), Error> {
        self.request(|reply| DispatchCommand::Create { mode, reply })
            .await
    }

    pub async fn update(&self, id: u32, mode: DisplayMode) -> Result<(), Error> {
        self.request(|reply| DispatchCommand::Update { id, mode, reply })
            .await
    }

    pub async fn delete(&self, id: u32) -> Result<(), Error> {
        self.request(|reply| DispatchCommand::Delete { id, reply })
            .await
    }

    async fn request<T>(
        &self,
        build: impl FnOnce(oneshot::Sender<Result<T, Error>>) -> DispatchCommand,
    ) -> Result<T, Error> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.command_tx
            .send(build(reply_tx))
            .map_err(|_| Error::DispatchClosed)?;
        reply_rx.await.map_err(|_| Error::DispatchClosed)?
    }
}

pub struct DisplayDispatch {
    backend: DisplayBackend,
    cancellation_token: CancellationToken,
    command_tx: mpsc::UnboundedSender<DispatchCommand>,
    command_rx: mpsc::UnboundedReceiver<DispatchCommand>,
    current_id: u32,
}

impl DisplayDispatch {
    pub fn new(backend: DisplayBackend, cancellation_token: CancellationToken) -> Self {
        let (command_tx, command_rx) = mpsc::unbounded_channel();
        DisplayDispatch {
            backend,
            cancellation_token,
            command_tx,
            command_rx,
            current_id: 0,
        }
    }

    pub fn handle(&self) -> DisplayDispatchHandle {
        DisplayDispatchHandle {
            command_tx: self.command_tx.clone(),
        }
    }

    pub fn run(self) {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("failed to build display runtime");
        let local_set = LocalSet::new();

        runtime.block_on(local_set.run_until(dispatch_loop(
            self.backend,
            self.cancellation_token,
            self.command_rx,
            self.current_id,
        )));
    }
}

async fn dispatch_loop(
    backend: DisplayBackend,
    cancellation_token: CancellationToken,
    mut command_rx: mpsc::UnboundedReceiver<DispatchCommand>,
    mut current_id: u32,
) {
    let mut displays: HashMap<u32, Box<dyn DisplayHandle>> = HashMap::new();
    let mut tasks: JoinMap<u32, Result<(), Error>> = JoinMap::new();

    loop {
        tokio::select! {
            biased;
            _ = cancellation_token.cancelled() => break,
            Some((id, _)) = tasks.join_next() => {
                displays.remove(&id);
            }
            command = command_rx.recv() => {
                let Some(command) = command else {
                    break;
                };

                match command {
                    DispatchCommand::Create { mode, reply } => {
                        let id = current_id;
                        let token = cancellation_token.child_token();
                        let created = match backend {
                            DisplayBackend::Evdi => {
                                crate::linux::backends::evdi::EvdiDisplayRunner::new(id, token, mode)
                            }
                        };

                        let (handle, mut runner, parts) = match created {
                            Ok(created) => created,
                            Err(error) => {
                                let _ = reply.send(Err(error));
                                continue;
                            }
                        };

                        current_id += 1;

                        tasks.spawn_local(id, async move {
                            runner.run().await
                        });
                        displays.insert(id, handle);

                        let _ = reply.send(Ok((id, parts.rx)));
                    }
                    DispatchCommand::Update { id, mode, reply } => {
                        let result = match displays.get(&id) {
                            Some(handle) => handle.resize(mode).await,
                            None => Err(Error::DisplayNotFound(id)),
                        };
                        let _ = reply.send(result);
                    }
                    DispatchCommand::Delete { id, reply } => {
                        let Some(handle) = displays.remove(&id) else {
                            let _ = reply.send(Err(Error::DisplayNotFound(id)));
                            continue;
                        };

                        handle.cancel();
                        while let Some((done_id, _)) = tasks.join_next().await {
                            displays.remove(&done_id);
                            if done_id == id {
                                break;
                            }
                        }

                        let _ = reply.send(Ok(()));
                    }
                }
            }
        }
    }

    cancellation_token.cancel();
    while tasks.join_next().await.is_some() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn unknown_display_returns_not_found() {
        let cancellation_token = CancellationToken::new();
        let dispatch = DisplayDispatch::new(DisplayBackend::Evdi, cancellation_token.clone());
        let handle = dispatch.handle();
        let display_thread = std::thread::spawn(move || dispatch.run());

        assert!(matches!(
            handle
                .update(
                    42,
                    DisplayMode {
                        width: 1920,
                        height: 1080,
                        refresh_rate: 60,
                    },
                )
                .await,
            Err(Error::DisplayNotFound(42))
        ));
        assert!(matches!(
            handle.delete(42).await,
            Err(Error::DisplayNotFound(42))
        ));

        cancellation_token.cancel();
        let _ = display_thread.join();
    }

    #[tokio::test]
    async fn handle_after_shutdown_returns_dispatch_closed() {
        let cancellation_token = CancellationToken::new();
        let dispatch = DisplayDispatch::new(DisplayBackend::Evdi, cancellation_token.clone());
        let handle = dispatch.handle();
        let display_thread = std::thread::spawn(move || dispatch.run());

        cancellation_token.cancel();
        let _ = display_thread.join();

        assert!(matches!(
            handle
                .create(DisplayMode {
                    width: 1920,
                    height: 1080,
                    refresh_rate: 60,
                })
                .await,
            Err(Error::DispatchClosed)
        ));
    }
}
