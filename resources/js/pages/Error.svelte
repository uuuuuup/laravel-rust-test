<script lang="ts">
    interface Props {
        error: {
            status: number;
            message: string;
        };
    }

    let { error }: Props = $props();
</script>

<p>{error.status}: {error.message}</p>
