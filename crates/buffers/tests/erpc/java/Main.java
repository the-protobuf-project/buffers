import com.example.mirror.v1.services_p_v1_mirror_service.client.p_v1_MirrorServiceClient;
import com.example.mirror.v1.services_p_v1_mirror_service.common.enums.p_v1_Color;
import com.example.mirror.v1.services_p_v1_mirror_service.common.structs.p_v1_Part;
import com.example.mirror.v1.services_p_v1_mirror_service.common.structs.p_v1_Whole;
import com.example.mirror.v1.services_p_v1_mirror_service.common.structs.p_v1_Whole_counts_entry;
import io.github.embeddedrpc.erpc.auxiliary.Reference;
import io.github.embeddedrpc.erpc.client.ClientManager;
import io.github.embeddedrpc.erpc.codec.BasicCodecFactory;
import io.github.embeddedrpc.erpc.transport.TCPTransport;
import java.net.ConnectException;
import java.util.Arrays;
import java.util.List;

/** Sends one message to mirror.py and checks what comes back. Status 9: nobody listens yet. */
public final class Main {
    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    public static void main(String[] args) throws Exception {
        TCPTransport transport = null;
        try {
            transport = new TCPTransport("127.0.0.1", Integer.parseInt(args[0]));
        } catch (ConnectException e) {
            System.exit(9);
        }
        p_v1_Part part = new p_v1_Part("part", 2);
        p_v1_Whole whole = new p_v1_Whole(
                -(1L << 40), 4000000000L, 1.5, true, true, "set", false, "", new byte[] {0, -1}, p_v1_Color.p_v1_Color_COLOR_RED,
                part, List.of(part, part), new int[] {1, -2, 3}, List.of(new p_v1_Whole_counts_entry("k", 9)),
                true, 13, List.of(), 15);
        Reference<p_v1_Whole> resp = new Reference<>();
        ClientManager manager = new ClientManager(transport, new BasicCodecFactory());
        int status = new p_v1_MirrorServiceClient(manager).p_v1_MirrorService_Mirror(whole, resp);
        p_v1_Whole got = resp.get();
        check(status == 42, "status " + status);
        check(got.get_long_one() == -(1L << 40) && got.get_unsigned_one() == 4000000000L, "integers");
        check(got.get_has_maybe() && got.get_maybe().equals("set") && !got.get_has_absent(), "optional strings");
        check(Arrays.equals(got.get_raw(), new byte[] {0, -1}), "bytes");
        check(got.get_color() == p_v1_Color.p_v1_Color_COLOR_RED, "enum");
        check(got.get_parts().size() == 2 && got.get_parts().get(1).get_name().equals("part"), "list");
        check(got.get_three()[1] == -2 && got.get_counts().get(0).get_value() == 9, "array and map");
        check(got.get_has_number() && got.get_number() == 13 && got.get_maybe_part().isEmpty(), "optional");
        check(got.get_class_() == 15, "class");
        transport.close();
    }
}
