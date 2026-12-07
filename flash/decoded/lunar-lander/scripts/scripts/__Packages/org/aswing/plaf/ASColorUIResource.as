class org.aswing.plaf.ASColorUIResource extends org.aswing.ASColor implements org.aswing.plaf.UIResource
{
   function ASColorUIResource(rgb, alpha)
   {
      super(rgb,alpha);
   }
   static function createResourceColor(color)
   {
      return new org.aswing.plaf.ASColorUIResource(color.getRGB(),color.getAlpha());
   }
}
