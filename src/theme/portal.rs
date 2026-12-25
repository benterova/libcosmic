use ashpd::desktop::Color;
use ashpd::desktop::settings::{ColorScheme, Contrast};
use iced::futures::{self, SinkExt, StreamExt};
use iced_futures::stream;
use tracing::error;

#[derive(Debug, Clone)]
pub enum Desktop {
    Accent(Color),
    ColorScheme(ColorScheme),
    Contrast(Contrast),
}

#[cold]
pub fn desktop_settings() -> iced_futures::Subscription<Desktop> {
    iced_futures::Subscription::run(|| {
        stream::channel(10, |mut tx: futures::channel::mpsc::Sender<Desktop>| {
            async move {
                let mut attempts = 0;
                loop {
                    let Ok(settings) = ashpd::desktop::settings::Settings::new().await else {
                        error!("Failed to create the settings proxy");
                        retry_delay(&mut attempts).await;
                        continue;
                    };

                    match settings.color_scheme().await {
                        Ok(color_scheme) => {
                            let _ = tx.send(Desktop::ColorScheme(color_scheme)).await;
                        }
                        Err(err) => error!("Failed to get the color scheme {err:?}"),
                    };

                    // The contrast is not sent: nothing uses it yet, and each message draws
                    // the window again.
                    let Ok(mut color_schemes) = settings.receive_color_scheme_changed().await
                    else {
                        error!("Failed to receive color scheme changes");
                        retry_delay(&mut attempts).await;
                        continue;
                    };

                    while let Some(color_scheme) = color_schemes.next().await {
                        _ = tx.send(Desktop::ColorScheme(color_scheme)).await;
                        // Reset the attempts counter if we successfully received a change
                        attempts = 0;
                    }
                    retry_delay(&mut attempts).await;
                }
            }
        })
    })
}

async fn retry_delay(attempts: &mut u32) {
    #[cfg(feature = "tokio")]
    ::tokio::time::sleep(::tokio::time::Duration::from_secs(
        2_u64.saturating_pow(*attempts),
    ))
    .await;
    #[cfg(not(feature = "tokio"))]
    {
        futures::future::pending::<()>().await;
        unreachable!();
    }
    #[allow(unreachable_code)]
    {
        *attempts += 1;
    }
}
