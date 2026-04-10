const CLOUD_INIT_TEMPLATE: &str = include_str!("../../../docker/cloud-init.yaml");

pub fn generate_cloud_init(ssh_public_key: &str, image_tag: &str) -> String {
    CLOUD_INIT_TEMPLATE
        .replace("{{SSH_PUBLIC_KEY}}", ssh_public_key)
        .replace("{{IMAGE_TAG}}", image_tag)
}
