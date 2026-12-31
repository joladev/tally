use std::net::IpAddr;

use maxminddb::{MaxMindDbError, Reader, path};

static DATABASE: &[u8] = include_bytes!("../geoip/user-country.mmdb");

const NO_COUNTRY: &str = "-";

pub struct GeoIp {
    reader: Reader<&'static [u8]>,
}

impl GeoIp {
    pub fn load() -> Result<GeoIp, MaxMindDbError> {
        let reader = Reader::from_source(DATABASE)?;
        Ok(GeoIp { reader })
    }

    pub fn country<'a>(&'a self, country: &'a str, ip: Option<&str>) -> &'a str {
        if country != NO_COUNTRY {
            return country;
        }
        ip.and_then(|ip| ip.parse().ok())
            .and_then(|ip| self.lookup(ip))
            .unwrap_or(NO_COUNTRY)
    }

    fn lookup(&self, ip: IpAddr) -> Option<&str> {
        let country = self
            .reader
            .lookup(ip)
            .and_then(|found| found.decode_path(&path!["country", "iso_code"]));
        match country {
            Ok(country) => country,
            Err(err) => {
                tracing::debug!(%ip, %err, "country lookup failed");
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_up_the_country_only_when_the_line_has_none() {
        let geoip = GeoIp::load().unwrap();

        assert_eq!(geoip.country("-", Some("8.8.8.8")), "US");
        assert_eq!(geoip.country("GB", Some("8.8.8.8")), "GB");
        assert_eq!(geoip.country("-", None), "-");
    }
}
