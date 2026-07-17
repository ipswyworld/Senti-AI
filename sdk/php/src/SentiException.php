<?php

declare(strict_types=1);

namespace Senti\Sdk;

use Exception;

/**
 * Exception thrown for any non-2xx response from the Senti API.
 */
class SentiException extends Exception
{
    private int $statusCode;
    private string $errorCode;

    public function __construct(int $statusCode, string $errorCode, string $message)
    {
        parent::__construct($message);
        $this->statusCode = $statusCode;
        $this->errorCode  = $errorCode;
    }

    public function getStatusCode(): int
    {
        return $this->statusCode;
    }

    public function getErrorCode(): string
    {
        return $this->errorCode;
    }
}
