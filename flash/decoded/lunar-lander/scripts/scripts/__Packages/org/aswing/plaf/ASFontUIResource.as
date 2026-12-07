class org.aswing.plaf.ASFontUIResource extends org.aswing.ASFont implements org.aswing.plaf.UIResource
{
   function ASFontUIResource(_name, _size, _bold, _italic, _underline, _embedFonts)
   {
      super(_name,_size,_bold,_italic,_underline,_embedFonts);
   }
   static function createResourceFont(font)
   {
      return new org.aswing.plaf.ASFontUIResource(font.getName(),font.getSize(),font.getBold(),font.getItalic(),font.getUnderline(),font.getEmbedFonts());
   }
}
