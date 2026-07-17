# frozen_string_literal: true

require_relative "senti/client"
require_relative "senti/error"
require_relative "senti/results"
require_relative "senti/version"

module Senti
  # Convenience factory, mirroring create_client() in the Python/TS SDKs.
  def self.create_client(api_key:, **kwargs)
    Client.new(api_key: api_key, **kwargs)
  end
end
