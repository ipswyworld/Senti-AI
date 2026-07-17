using System;

namespace Senti
{
    /// <summary>
    /// Exception thrown when the Senti API returns an error response.
    /// </summary>
    public class SentiException : Exception
    {
        public int StatusCode { get; }
        public string Code { get; }

        public SentiException(int statusCode, string code, string message)
            : base(message)
        {
            StatusCode = statusCode;
            Code = code;
        }
    }
}
