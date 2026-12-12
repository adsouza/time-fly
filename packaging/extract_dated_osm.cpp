// Read the sorted planet in reverse section order. Retain the geometry
// dependencies of dated objects, even where the members have no dates.
#include <osmium/io/pbf_input.hpp>
#include <osmium/io/pbf_output.hpp>
#include <osmium/visitor.hpp>
#include <osmium/handler.hpp>
#include <iostream>
#include <vector>

struct Extract : osmium::handler::Handler {
    std::vector<bool> members, points;
    osmium::io::Writer *output = nullptr;
    size_t count = 0;
    static void mark(std::vector<bool>& ids, size_t id) {
        if (id >= ids.size()) ids.resize(id + 16777216);
        ids[id] = true;
    }
    static bool has(const std::vector<bool>& ids, size_t id) {
        return id < ids.size() && ids[id];
    }
    static bool dated(const osmium::OSMObject& obj) {
        for (const auto& tag : obj.tags()) {
            if (std::strcmp(tag.key(), "start_date") == 0 ||
                std::strcmp(tag.key(), "start_date:edtf") == 0) return true;
        }
        return false;
    }
    void relation(const osmium::Relation& r) {
        if (!dated(r)) return;
        const auto& t = r.tags();
        if (!(t["building"] || t["building:part"] || t.has_tag("type", "building") ||
              t["demolished:building"] || t["ruins:building"] ||
              t["abandoned:building"] || t["disused:building"] ||
              t["destroyed:building"] || t["razed:building"] ||
              t["removed:building"] || t["construction:building"])) return;
        for (const auto& member : r.members()) {
            if (member.type() == osmium::item_type::way) mark(members, member.positive_ref());
            if (member.type() == osmium::item_type::node) mark(points, member.positive_ref());
        }
        (*output)(r);
        ++count;
    }
    void way(const osmium::Way& w) {
        if (!has(members, w.positive_id()) && !dated(w)) return;
        for (const auto& node : w.nodes()) mark(points, node.positive_ref());
        (*output)(w);
        ++count;
    }
    void node(const osmium::Node& n) {
        if (has(points, n.positive_id()) || dated(n)) {
            (*output)(n);
            ++count;
        }
    }
    void scan(const char* part, osmium::osm_entity_bits::type type) {
        std::string name(part);
        osmium::io::Reader input(osmium::io::File(name+".pipe","pbf"), type,
                                  osmium::io::read_meta::no);
        osmium::io::Writer writer(osmium::io::File(name+".osm.pbf","pbf,add_metadata=false"),
                                  osmium::io::overwrite::allow);
        output = &writer;
        count = 0;
        osmium::apply(input, *this);
        input.close();
        writer.close();
        std::cerr << name << " selected " << count << std::endl;
    }
};
int main() {
    Extract extract;
    extract.scan("relations", osmium::osm_entity_bits::relation);
    extract.scan("ways", osmium::osm_entity_bits::way);
    extract.members.clear();
    extract.scan("nodes", osmium::osm_entity_bits::node);
}
