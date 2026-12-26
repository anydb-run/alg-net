use core::fmt;
use std::error::Error as StdError;

use aok::{OK, Void};
use mime_stream::{
  DEFAULT_MAX_FORM_TEXT_BYTE, Error, FormEvent, FormFileMeta, MultipartFormCfg, MultipartFormErr,
  MultipartFormParser, MultipartFormSink, parse_multipart_form_boundary,
};

#[ctor::ctor(unsafe)]
fn _log_init() {
  log_init::init();
}

#[derive(Default)]
struct CollectSink {
  fields: Vec<(String, Vec<u8>)>,
  files: Vec<(FormFileMeta, Vec<u8>)>,
  open_file: Option<(FormFileMeta, Vec<u8>)>,
  max_chunk_seen: usize,
  fail_on_text: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SinkErr(&'static str);

impl fmt::Display for SinkErr {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.0)
  }
}

impl StdError for SinkErr {}

impl MultipartFormSink for CollectSink {
  type Error = SinkErr;

  fn on_text_field(&mut self, name: &str, value: &[u8]) -> Result<(), Self::Error> {
    if self.fail_on_text == Some(name) {
      return Err(SinkErr("rejected text field"));
    }
    self.fields.push((name.to_owned(), value.to_vec()));
    Ok(())
  }

  fn on_file_start(&mut self, meta: FormFileMeta) -> Result<(), Self::Error> {
    assert!(self.open_file.is_none(), "nested file start");
    self.open_file = Some((meta, Vec::new()));
    Ok(())
  }

  fn on_file_chunk(&mut self, chunk: &[u8]) -> Result<(), Self::Error> {
    self.max_chunk_seen = self.max_chunk_seen.max(chunk.len());
    let (_, buf) = self.open_file.as_mut().expect("chunk without open file");
    buf.extend_from_slice(chunk);
    Ok(())
  }

  fn on_file_end(&mut self) -> Result<(), Self::Error> {
    let finished = self.open_file.take().expect("file end without open file");
    self.files.push(finished);
    Ok(())
  }
}

fn parse_with_chunks(
  boundary: &str,
  raw: &[u8],
  cfg: MultipartFormCfg,
  chunk_size: usize,
) -> Result<CollectSink, MultipartFormErr<SinkErr>> {
  let mut parser = MultipartFormParser::new(boundary, cfg)?;
  let mut sink = CollectSink::default();
  for chunk in raw.chunks(chunk_size.max(1)) {
    parser.feed(chunk, &mut sink)?;
  }
  parser.finish(&mut sink)?;
  Ok(sink)
}

#[test]
fn boundary_header_validation() -> Void {
  assert_eq!(
    parse_multipart_form_boundary("multipart/form-data; boundary=----WebKitFormBoundary7MA4")?,
    "----WebKitFormBoundary7MA4"
  );
  assert_eq!(
    parse_multipart_form_boundary("MULTIPART/FORM-DATA; charset=utf-8; boundary=\"abc-123\"")?,
    "abc-123"
  );
  assert_eq!(
    parse_multipart_form_boundary("application/json"),
    Err(Error::MalformedMime("expected multipart/form-data"))
  );
  assert_eq!(
    parse_multipart_form_boundary("multipart/form-data"),
    Err(Error::MalformedMime("missing multipart boundary"))
  );
  let too_long = format!("multipart/form-data; boundary={}", "x".repeat(71));
  assert_eq!(
    parse_multipart_form_boundary(&too_long),
    Err(Error::MalformedMime("multipart boundary exceeds 70 bytes"))
  );
  OK
}

#[test]
fn fragmented_chunks_preserve_crlf_false_boundaries_and_empty_file() -> Void {
  let boundary = "B7";
  // File payload tests:
  // - leading/trailing CRLF that belongs to the file (must NOT be over-stripped),
  // - false boundary prefixes `\r\n--B7_fake`, `\r\n--B7-bad`, `\r\n--B7 \rX`, `\r\r\r\n`,
  // - embedded `\0` and bare `\n--B7\n` bytes.
  let bin_payload =
    b"\r\n\0alpha\r\n--B7_fake\r\n--B7-bad\r\n--B7 \rX\r\r\r\n\n--B7\ntail\r\n".to_vec();

  let mut body = Vec::new();
  body.extend_from_slice(
    b"preamble ignored\r\n\
--B7\r\n\
Content-Disposition: form-data; name=\"key\"\r\n\
\r\n\
uploads/test.bin\r\n\
--B7\r\n\
Content-Disposition: form-data; name=\"x-amz-meta-note\"\r\n\
\r\n\
first\r\nsecond\r\n\
--B7\r\n\
Content-Disposition: form-data; name=\"empty\"; filename=\"empty.bin\"\r\n\
Content-Type: application/octet-stream\r\n\
\r\n\
\r\n\
--B7\r\n\
Content-Disposition: form-data; name=\"file\"; filename=\"bin.dat\"\r\n\
Content-Type: application/octet-stream\r\n\
\r\n",
  );
  body.extend_from_slice(&bin_payload);
  body.extend_from_slice(b"\r\n--B7--\r\n");

  for chunk_size in [1usize, 3, 7, 13, 64, body.len()] {
    let sink = parse_with_chunks(boundary, &body, MultipartFormCfg::default(), chunk_size)?;
    assert_eq!(
      sink.fields,
      vec![
        (String::from("key"), b"uploads/test.bin".to_vec()),
        (String::from("x-amz-meta-note"), b"first\r\nsecond".to_vec()),
      ],
      "fields mismatch at chunk_size={chunk_size}"
    );
    assert_eq!(sink.files.len(), 2);
    assert_eq!(
      sink.files[0].0,
      FormFileMeta {
        name: String::from("empty"),
        file_name: String::from("empty.bin"),
        content_type: Some(String::from("application/octet-stream")),
      }
    );
    assert!(sink.files[0].1.is_empty(), "empty file must emit 0 bytes");
    assert_eq!(
      sink.files[1].0,
      FormFileMeta {
        name: String::from("file"),
        file_name: String::from("bin.dat"),
        content_type: Some(String::from("application/octet-stream")),
      }
    );
    assert_eq!(
      sink.files[1].1, bin_payload,
      "binary payload mismatch at chunk_size={chunk_size}"
    );
  }
  OK
}

#[test]
fn large_file_streams_without_whole_body_buffering() -> Void {
  let boundary = "stream-bound";
  let payload_len = 2 * 1024 * 1024 + 313;
  let mut body = Vec::with_capacity(payload_len + 256);
  body.extend_from_slice(
    b"--stream-bound\r\n\
Content-Disposition: form-data; name=\"policy\"\r\n\
\r\n\
eyJleHBpcmF0aW9uIjoiMjAzMCJ9\r\n\
--stream-bound\r\n\
Content-Disposition: form-data; name=\"file\"; filename=\"big.bin\"\r\n\
Content-Type: application/octet-stream\r\n\
\r\n",
  );
  let pattern: Vec<u8> = (0..payload_len)
    .map(|i| match i % 17 {
      0 => b'\r',
      1 => b'\n',
      n => (n as u8).wrapping_mul(19),
    })
    .collect();
  body.extend_from_slice(&pattern);
  // Closing boundary omits optional trailing CRLF to cover EOF right after `--`.
  body.extend_from_slice(b"\r\n--stream-bound--");

  let chunk_size = 4096usize;
  let sink = parse_with_chunks(boundary, &body, MultipartFormCfg::default(), chunk_size)?;
  assert_eq!(sink.fields.len(), 1);
  assert_eq!(sink.files.len(), 1);
  assert_eq!(sink.files[0].1.len(), payload_len);
  assert_eq!(sink.files[0].1, pattern);
  assert!(
    sink.max_chunk_seen <= chunk_size,
    "streamed chunk exceeded caller chunk size: {} > {}",
    sink.max_chunk_seen,
    chunk_size
  );
  OK
}

#[test]
fn text_budget_header_limits_and_malformed_streams_reject() -> Void {
  let boundary = "b";

  // 1. Exact 64 KiB across two text fields succeeds; +1 byte rejects immediately.
  let mut ok_64k = Vec::new();
  ok_64k.extend_from_slice(b"--b\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n");
  ok_64k.extend(std::iter::repeat_n(b'a', 32 * 1024));
  ok_64k.extend_from_slice(b"\r\n--b\r\nContent-Disposition: form-data; name=\"c\"\r\n\r\n");
  ok_64k.extend(std::iter::repeat_n(b'c', 32 * 1024));
  ok_64k.extend_from_slice(b"\r\n--b--\r\n");

  let sink_ok = parse_with_chunks(boundary, &ok_64k, MultipartFormCfg::default(), 7)?;
  assert_eq!(sink_ok.fields.len(), 2);
  assert_eq!(
    sink_ok.fields[0].1.len() + sink_ok.fields[1].1.len(),
    DEFAULT_MAX_FORM_TEXT_BYTE
  );

  let mut over_64k = ok_64k.clone();
  let insert_at = over_64k.len() - b"\r\n--b--\r\n".len();
  over_64k.insert(insert_at, b'z');
  assert_eq!(
    parse_with_chunks(boundary, &over_64k, MultipartFormCfg::default(), 7).err(),
    Some(MultipartFormErr::Parse(Error::FormTextTooLarge {
      limit: DEFAULT_MAX_FORM_TEXT_BYTE,
    }))
  );

  // 2. Single header line limit and total header budget reject.
  let long_hdr = format!(
    "--b\r\nContent-Disposition: form-data; name=\"{}\"\r\n\r\nv\r\n--b--\r\n",
    "k".repeat(80)
  );
  let cfg_small_line = MultipartFormCfg {
    max_header_line_byte: 40,
    ..MultipartFormCfg::default()
  };
  assert_eq!(
    parse_with_chunks(boundary, long_hdr.as_bytes(), cfg_small_line, 5).err(),
    Some(MultipartFormErr::Parse(Error::HeaderLineTooLong {
      limit: 40,
    }))
  );

  let cfg_small_hdr = MultipartFormCfg {
    max_header_total_byte: 48,
    ..MultipartFormCfg::default()
  };
  assert_eq!(
    parse_with_chunks(boundary, long_hdr.as_bytes(), cfg_small_hdr, 5).err(),
    Some(MultipartFormErr::Parse(Error::HeaderTooLarge { limit: 48 }))
  );

  // 3. Unclosed stream and missing Content-Disposition reject.
  let unclosed = b"--b\r\nContent-Disposition: form-data; name=\"k\"\r\n\r\nval";
  assert_eq!(
    parse_with_chunks(boundary, unclosed, MultipartFormCfg::default(), 3).err(),
    Some(MultipartFormErr::Parse(Error::MalformedMime(
      "unclosed multipart stream"
    )))
  );

  let no_disp = b"--b\r\nContent-Type: text/plain\r\n\r\nval\r\n--b--\r\n";
  assert_eq!(
    parse_with_chunks(boundary, no_disp, MultipartFormCfg::default(), 3).err(),
    Some(MultipartFormErr::Parse(Error::MalformedHeader(
      "missing Content-Disposition header"
    )))
  );

  // 4. Sink error short-circuits immediately.
  let mut parser = MultipartFormParser::new(boundary, MultipartFormCfg::default())?;
  let mut sink = CollectSink {
    fail_on_text: Some("a"),
    ..CollectSink::default()
  };
  assert_eq!(
    parser.feed(&ok_64k, &mut sink),
    Err(MultipartFormErr::Sink(SinkErr("rejected text field")))
  );

  // 5. Event-pull parity against a single file chunk.
  let one_file = b"--b\r\nContent-Disposition: form-data; name=\"file\"; filename=\"x.txt\"\r\n\r\nhello\r\n--b--\r\n";
  let mut ev_parser = MultipartFormParser::from_content_type(
    "multipart/form-data; boundary=b",
    MultipartFormCfg::default(),
  )?;
  let mut pos = 0usize;
  let mut streamed = Vec::new();
  let mut saw_end = false;
  loop {
    match ev_parser.next_event(one_file, &mut pos)? {
      FormEvent::NeedMore | FormEvent::Finished => break,
      FormEvent::FileStart(meta) => assert_eq!(meta.file_name, "x.txt"),
      FormEvent::FileData(slice) => streamed.extend_from_slice(slice),
      FormEvent::FileEnd => saw_end = true,
      FormEvent::TextField { .. } => {}
    }
  }
  assert_eq!(ev_parser.finish_events()?, FormEvent::Finished);
  assert!(saw_end);
  assert_eq!(streamed, b"hello");
  OK
}
