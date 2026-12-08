class org.aswing.plaf.basic.border.ToolTipBorder extends org.aswing.border.LineBorder implements org.aswing.plaf.UIResource
{
   static var instance;
   function ToolTipBorder(color)
   {
      super(null,color,1);
   }
   static function createInstance()
   {
      if(instance == null)
      {
         instance = new org.aswing.plaf.basic.border.ToolTipBorder(org.aswing.UIManager.getColor("ToolTip.borderColor"));
      }
      return instance;
   }
}
