# frozen_string_literal: true

module Senti
  # Raised for any non-2xx response from the Senti API.
  class Error < StandardError
    attr_reader :status_code, :code

    def initialize(status_code, code, message)
      super(message)
      @status_code = status_code
      @code = code
    end
  end
end
