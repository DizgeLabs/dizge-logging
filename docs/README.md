# Documentation

Start with the [README of the repository](../README.md). It installs the library and writes a first
record. A *record* is one log entry: one line of JSON.

Each page here answers one question, and you can read them in any order. The first ones matter to
every service, the later ones only to some.

1. [Log an error](log-an-error.md): what failed, and what caused it
2. [Follow a request](follow-a-request.md): find all the records of one request, also across services
3. [Log HTTP requests](log-http-requests.md): one record for each request of an axum service
4. [Change the level](change-the-level.md): see more or fewer records, without a restart
5. [What is masked](what-is-masked.md): which secrets are kept out of a record, and which are not
6. [Send spans to OpenTelemetry](send-spans-to-opentelemetry.md): connect records to a trace
7. [Several services in one program](several-services-in-one-program.md): each record names its own
   service
8. [Fields of a record](fields-of-a-record.md): every field, and the rules for your own

The output on these pages is real, but shortened to the fields the page is about. Every record also
says when it was written, by which service and at which level.
[Fields of a record](fields-of-a-record.md) lists them all.

To change the library itself, read [How it works](development/how-it-works.md).
