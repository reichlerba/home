
# API

All endpoints are served by the Cloudflare Worker.

The frontend must communicate with the backend through HTTPS. Private endpoints require a device token in the Authorization header:

    Authorization: Bearer <device-token>

## GET /api/health

Public health check.

Response:

    {
      "status": "ok"
    }

## POST /api/devices/enroll

Enrolls a new device.

This endpoint does not require an existing device token. It requires the enrollment secret.

Request:

    {
      "enrollment_secret": "<enrollment-secret>",
      "device_name": "My laptop"
    }

Successful response:

    {
      "device_id": 1,
      "device_name": "My laptop",
      "token": "<new-device-token>"
    }

The plaintext device token is returned only once. The frontend must save it locally.

Errors:
- 400: Invalid request body or device name.
- 403: Invalid enrollment secret.
- 409: Maximum active device limit reached.

## GET /api/devices

Lists enrolled devices. Requires device authentication.

Response:

    {
      "devices": [
        {
          "device_id": 1,
          "device_name": "My laptop",
          "created_at": "2026-12-05 12:00:00",
          "last_used_at": "2026-12-05 12:10:00",
          "revoked_at": null
        }
      ]
    }

Revoked devices are included. Token hashes and plaintext tokens are never returned.

Errors:
- 401: Missing, invalid, or revoked device token.

## POST /api/devices/revoke

Revokes an active device. Requires device authentication.

Request:

    {
      "device_id": 1
    }

Successful response:

    {
      "revoked": true,
      "device_id": 1
    }

Errors:
- 400: Invalid request body or device ID.
- 401: Missing, invalid, or revoked device token.
- 404: Device does not exist or is already revoked.

A device may revoke itself. Its token will no longer authenticate subsequent requests.

## Injection API

All Injection endpoints require an authenticated device token:

`Authorization: Bearer <device-token>`

All enrolled devices access the same injection history, settings, inventory, and
reminder schedule. Device authentication identifies the requesting device; it
does not select a separate dataset.

The backend derives `created_by_device_id` from the authenticated token. Clients
must not supply a device ID or user ID to select or partition Injection data.

### GET /api/injections?today=YYYY-MM-DD

Returns the shared Injection state.

The `today` parameter is required and must be the requesting phone's current
local calendar date. The backend does not use its own clock or timezone to
calculate the no-history recommendation.

Response:

```json
{
  "injections": [],
  "settings": {
    "interval_days": 14,
    "reminder_time": "16:00"
  },
  "inventory": {
    "pens_remaining": 3
  },
  "last_injection": null,
  "recommended_next": {
    "date": "2026-12-11",
    "time": "16:00",
    "side": "left"
  },
  "scheduled_reminder": {
    "date": "2026-12-11",
    "time": "16:00",
    "side": "left",
    "source": "recommended"
  },
  "inventory_warning": false
}
```

`recommended_next` is calculated from injection history and settings.

With no injection history, the recommendation is tomorrow at the configured
reminder time, using the left side.

`scheduled_reminder` is not an independent recommendation. It represents the
date/time currently selected for the reminder:
- `source: "recommended"` means it follows `recommended_next`.
- `source: "manual"` means it uses the saved manual date/time override.

The scheduled reminder's side always follows the recommended next side.

### POST /api/injections

Records an actual injection.

Request:

```json
{
  "request_id": "550e8400-e29b-41d4-a716-446655440000",
  "occurred_at_utc_ms": 1796976000000,
  "local_date": "2026-12-10",
  "local_time": "21:00",
  "time_zone": "America/Phoenix",
  "side": "left"
}
```

Fields:

- `request_id`: Client-generated UUID used as an idempotency key.
- `occurred_at_utc_ms`: Actual injection instant as Unix epoch milliseconds.
- `local_date`: Local calendar date at the time of injection.
- `local_time`: Local clock time in `HH:MM` format.
- `time_zone`: IANA time-zone identifier, such as `America/Phoenix`.
- `side`: `left` or `right`.

The backend validates that the UTC instant corresponds to the supplied local
date/time and timezone.

The backend derives `created_by_device_id` from the authenticated device token.

On success, the endpoint returns the refreshed Injection state, including the
new recommendation, updated inventory, and `inventory_warning`.

Recording an injection is atomic:
1. Insert the history event.
2. Decrement inventory if the current count is greater than zero.
3. Clear the manual reminder override.
4. Complete internal processing.

An injection is recorded even if inventory is already zero. In that case,
inventory remains zero and `inventory_warning` is true.

Repeating the same request ID with the same payload is safe and does not create
a duplicate event or decrement inventory again. Reusing a request ID with a
different payload returns `409 Conflict`.

A successful recording clears any manual reminder override. The recommendation
is recalculated from the most recent actual injection.

### PUT /api/injections/settings

Updates the shared injection settings.

Request:

```json
{
  "interval_days": 14,
  "reminder_time": "16:00"
}
```

- `interval_days` must be between 1 and 365.
- `reminder_time` must use `HH:MM` in 24-hour local time.

Response:

```json
{
  "updated": true
}
```

Changing these settings does not clear an existing manual reminder override.

### PUT /api/injections/reminder

Sets a manual reminder date/time override.

Request:

```json
{
  "date": "2026-12-22",
  "time": "16:00"
}
```

Response:

```json
{
  "updated": true
}
```

The override changes the scheduled reminder only. It does not change the
calculated recommendation or recommended side.

### DELETE /api/injections/reminder

Clears the manual reminder override.

Response:

```json
{
  "updated": true
}
```

The scheduled reminder will once again follow the calculated recommendation.

### POST /api/injections/inventory/adjust

Adjusts the shared pen inventory.

Request:

```json
{
  "delta": 2
}
```

A positive delta adds pens. A negative delta removes pens.

Response:

```json
{
  "pens_remaining": 5
}
```

The resulting inventory must remain between 0 and 65535. An adjustment that
would violate this constraint returns `409 Conflict`.

### Injection API errors

- `400 Bad Request`: Invalid JSON, date, time, side, timezone, timestamp,
  request ID, interval, or inventory adjustment.
- `401 Unauthorized`: Missing, invalid, or revoked device token.
- `404 Not Found`: Unknown GET route.
- `409 Conflict`: Reused request ID with a different payload, or an inventory
  adjustment that would produce an invalid count.
- `500 Internal Server Error`: Unexpected database or backend failure.

No Injection endpoint exposes device token hashes or accepts a client-selected
user/device dataset.

## GET /api/db-test

Temporary diagnostic endpoint. Requires device authentication.

Response:

    {
      "status": "ok",
      "database": "connected",
      "result": 1
    }

This endpoint should be removed when it is no longer needed.

## Authentication rules

- The enrollment secret is stored only as a Cloudflare Worker secret.
- Device tokens are generated using cryptographically secure randomness.
- Only SHA-256 token hashes are stored in D1.
- Every private endpoint validates the device token on the backend.
- Revoked devices cannot authenticate.
- The backend enforces a maximum of 12 active devices.
- CORS is not an authentication mechanism.
