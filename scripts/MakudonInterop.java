import java.io.*;
import java.nio.file.*;
import java.util.*;
import io.github.xrisium.makudon.data.*;
import io.github.xrisium.makudon.domain.*;
import kotlin.Unit;

/** Exercises the actual local Makudon JVM archive implementation; no Android/phone APIs. */
public class MakudonInterop {
    public static void main(String[] args) throws Exception {
        Path root=Path.of(args[0]);
        File input=new File(Files.readString(root.resolve("pc-zip-path.txt")));
        PreparedArchive prepared=LibraryArchive.INSTANCE.read(input,root.resolve("phone-materials").toFile(),()->Unit.INSTANCE,false,true,NameSuffix.Companion.getNumeric(),bytes->Unit.INSTANCE);
        if(prepared.getInventory().getNodes().size()!=5) throw new AssertionError("inventory");
        ArrayList<ExportItem> items=new ArrayList<>();
        for(ArchiveNode node:prepared.getInventory().getNodes()) {
            Entry entry=new Entry(node.getId(),node.getName(),node.getParent(),node.getKind(),node.getModified(),node.getModified(),node.getModified(),node.getBytes(),"",false,null,node.getImage());
            items.add(new ExportItem(entry,node.getSourcePath()));
            if(node.getKind()!=DocumentKind.Folder) {
                byte[] original=Files.readAllBytes(root.resolve("桌面文稿").resolve(node.getSourcePath()));
                byte[] expected=node.getKind()==DocumentKind.Image?original:TextRules.INSTANCE.bytes(TextRules.INSTANCE.decode(original,true));
                if(!Arrays.equals(expected,prepared.material(node.getId()))) throw new AssertionError(node.getSourcePath());
            }
        }
        LibraryArchive.INSTANCE.writeMaterials(root.resolve("makudon.zip").toFile(),new ArchiveExport(items,Collections.emptyList()),id->prepared.material(id),()->Unit.INSTANCE);
        System.out.println("PASS: Shuttle ZIP -> Makudon read/material -> Makudon writeMaterials");
    }
}
