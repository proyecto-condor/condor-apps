import IdentityLookup

/// iOS hands this extension messages from unknown senders, only once the person turns the
/// filter on in Settings. It decides offline, with the list the tunnel keeps: a link to a listed
/// site sends the message to Junk. It never defers to the network (that would send the sender
/// and the text), keeps nothing and logs no part of a message.
final class MessageFilterExtension: ILMessageFilterExtension {}

extension MessageFilterExtension: ILMessageFilterQueryHandling {
    func handle(
        _ queryRequest: ILMessageFilterQueryRequest,
        context: ILMessageFilterExtensionContext,
        completion: @escaping (ILMessageFilterQueryResponse) -> Void
    ) {
        let response = ILMessageFilterQueryResponse()
        response.action = verdict(for: queryRequest.messageBody) == .junk ? .junk : .none
        completion(response)
    }

    private func verdict(for body: String?) -> MessageVerdict {
        guard
            let body,
            let shipped = Bundle.main.url(forResource: "threat-list", withExtension: "txt")
        else {
            return .allow
        }
        // Without the shared folder the core falls back to the shipped list.
        let kept = SharedFolder.listURL?.path ?? ""
        return classifyMessageText(listPath: kept, sourcePath: shipped.path, text: body)
    }
}
