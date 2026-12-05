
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
