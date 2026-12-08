class org.aswing.plaf.basic.icon.FrameIcon implements org.aswing.plaf.UIResource, org.aswing.Icon
{
   var color;
   var height;
   var width;
   static var DEFAULT_ICON_WIDTH = 13;
   function FrameIcon(width)
   {
      this.width = width;
      this.height = width;
      this.color = org.aswing.UIManager.getColor("Frame.activeCaptionText");
   }
   function getColor()
   {
      return this.color;
   }
   function getIconWidth()
   {
      return this.width;
   }
   function getIconHeight()
   {
      return this.height;
   }
   function paintIcon(com, g, x, y)
   {
   }
   function uninstallIcon(com)
   {
   }
}
