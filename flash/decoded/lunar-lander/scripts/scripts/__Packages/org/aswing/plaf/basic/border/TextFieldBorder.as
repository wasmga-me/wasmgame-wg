class org.aswing.plaf.basic.border.TextFieldBorder extends org.aswing.plaf.basic.border.TextBorder
{
   static var instance;
   function TextFieldBorder(shadow, darkShadow, light, highlight)
   {
      super(shadow,darkShadow,light,highlight);
   }
   static function createInstance()
   {
      if(instance == null)
      {
         instance = new org.aswing.plaf.basic.border.TextFieldBorder(org.aswing.UIManager.getColor("TextField.shadow"),org.aswing.UIManager.getColor("TextField.darkShadow"),org.aswing.UIManager.getColor("TextField.light"),org.aswing.UIManager.getColor("TextField.highlight"));
      }
      return instance;
   }
}
