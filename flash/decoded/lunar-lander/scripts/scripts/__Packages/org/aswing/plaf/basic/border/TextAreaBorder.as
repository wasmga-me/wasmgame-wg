class org.aswing.plaf.basic.border.TextAreaBorder extends org.aswing.plaf.basic.border.TextBorder
{
   static var instance;
   function TextAreaBorder(shadow, darkShadow, light, lighlight)
   {
      super(shadow,darkShadow,light,lighlight);
   }
   static function createInstance()
   {
      if(instance == null)
      {
         instance = new org.aswing.plaf.basic.border.TextAreaBorder(org.aswing.UIManager.getColor("TextArea.shadow"),org.aswing.UIManager.getColor("TextArea.darkShadow"),org.aswing.UIManager.getColor("TextArea.light"),org.aswing.UIManager.getColor("TextArea.highlight"));
      }
      return instance;
   }
}
